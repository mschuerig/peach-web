use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{IdbDatabase, IdbOpenDbRequest, IdbRequest, IdbTransactionMode};

use domain::ports::StorageError;
use domain::records::{
    CONTINUOUS_RHYTHM_MATCHING_STORE, PITCH_DISCRIMINATION_STORE, PITCH_MATCHING_STORE,
    RHYTHM_OFFSET_DETECTION_STORE, TrainingRecord,
};

const DB_NAME: &str = "peach";
const DB_VERSION: u32 = 3;
const TIMESTAMP_INDEX: &str = "timestamp";

/// Central registry of all IndexedDB object store names.
/// New disciplines add their store name here; all store creation, deletion,
/// and iteration derive from this single source of truth.
pub const STORE_NAMES: &[&str] = &[
    PITCH_DISCRIMINATION_STORE,
    PITCH_MATCHING_STORE,
    RHYTHM_OFFSET_DETECTION_STORE,
    CONTINUOUS_RHYTHM_MATCHING_STORE,
];

/// Legacy store names from DB versions 1-2. Deleted on upgrade to v3.
const LEGACY_STORE_NAMES: &[&str] = &["comparison_records"];

pub struct IndexedDbStore {
    db: IdbDatabase,
}

impl IndexedDbStore {
    pub async fn open() -> Result<Self, StorageError> {
        let factory = web_sys::window()
            .ok_or_else(|| StorageError::DatabaseOpenFailed("No window".into()))?
            .indexed_db()
            .map_err(|e| StorageError::DatabaseOpenFailed(format!("{e:?}")))?
            .ok_or_else(|| StorageError::DatabaseOpenFailed("IndexedDB not available".into()))?;

        let open_request = factory
            .open_with_u32(DB_NAME, DB_VERSION)
            .map_err(|e| StorageError::DatabaseOpenFailed(format!("{e:?}")))?;

        // Handle onupgradeneeded — create object stores from the registry.
        // unwrap()s here are acceptable: this JS closure runs synchronously during
        // IDB upgrade, where event.target()/result() are guaranteed by the browser,
        // and store creation failure means a fundamentally broken database that
        // should surface as a panic rather than be silently ignored.
        let on_upgrade = Closure::once(move |event: web_sys::IdbVersionChangeEvent| {
            let db: IdbDatabase = event
                .target()
                .unwrap()
                .unchecked_into::<IdbOpenDbRequest>()
                .result()
                .unwrap()
                .unchecked_into();

            // Remove legacy stores from previous DB versions
            for &name in LEGACY_STORE_NAMES {
                if db.object_store_names().contains(name) {
                    db.delete_object_store(name).unwrap();
                }
            }

            // Create all registered stores that don't yet exist
            for &name in STORE_NAMES {
                if !db.object_store_names().contains(name) {
                    let params = web_sys::IdbObjectStoreParameters::new();
                    params.set_auto_increment(true);
                    let store = db
                        .create_object_store_with_optional_parameters(name, &params)
                        .unwrap();
                    store
                        .create_index_with_str(TIMESTAMP_INDEX, TIMESTAMP_INDEX)
                        .unwrap();
                }
            }
        });
        open_request.set_onupgradeneeded(Some(on_upgrade.as_ref().unchecked_ref()));
        on_upgrade.forget();

        // Cast open_request to IdbRequest for the future
        let request_for_future: IdbRequest = open_request.unchecked_into();

        let db_jsvalue = idb_request_to_future(request_for_future)
            .await
            .map_err(|e| StorageError::DatabaseOpenFailed(format!("{e:?}")))?;

        let db: IdbDatabase = db_jsvalue.unchecked_into();
        Ok(Self { db })
    }

    /// Save a training record to the appropriate object store, dispatched by variant.
    pub async fn save_record(&self, record: &TrainingRecord) -> Result<(), StorageError> {
        let store_name = record.store_name();

        let js_value = serialize_record(record)?;

        let transaction = self
            .db
            .transaction_with_str_and_mode(store_name, IdbTransactionMode::Readwrite)
            .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?;

        let store = transaction
            .object_store(store_name)
            .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?;

        let request = store
            .add(&js_value)
            .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?;

        idb_request_to_future(request)
            .await
            .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?;

        Ok(())
    }

    /// Fetch, deserialize, and wrap every record from one store.
    ///
    /// A single record that fails to deserialize is logged and skipped (incrementing
    /// `skipped`) rather than aborting the whole batch — one malformed row must not
    /// wipe the user's entire history (PEF-031). A store-level read failure still
    /// propagates as `Err`.
    async fn fetch_records_from_store<F>(
        &self,
        store_name: &str,
        parse: F,
        skipped: &mut usize,
    ) -> Result<Vec<TrainingRecord>, StorageError>
    where
        F: Fn(JsValue) -> Result<TrainingRecord, serde_wasm_bindgen::Error>,
    {
        let values = self.fetch_jsvalues_from_store(store_name).await?;
        let mut records = Vec::with_capacity(values.len());
        for value in values {
            match parse(value) {
                Ok(record) => records.push(record),
                Err(e) => {
                    *skipped += 1;
                    log::warn!("Skipping malformed record in store '{store_name}': {e}");
                }
            }
        }
        Ok(records)
    }

    /// Fetch all training records from all populated stores, wrapped in TrainingRecord.
    ///
    /// When adding a new `TrainingRecord` variant, add a corresponding fetch line here.
    /// The compiler enforces exhaustive matches in `save_record` and `store_name`,
    /// but this method must be updated manually.
    pub async fn fetch_all_records(&self) -> Result<Vec<TrainingRecord>, StorageError> {
        let mut all = Vec::new();
        let mut skipped = 0usize;

        all.extend(
            self.fetch_records_from_store(
                PITCH_DISCRIMINATION_STORE,
                |v| serde_wasm_bindgen::from_value(v).map(TrainingRecord::PitchDiscrimination),
                &mut skipped,
            )
            .await?,
        );
        all.extend(
            self.fetch_records_from_store(
                PITCH_MATCHING_STORE,
                |v| serde_wasm_bindgen::from_value(v).map(TrainingRecord::PitchMatching),
                &mut skipped,
            )
            .await?,
        );
        all.extend(
            self.fetch_records_from_store(
                RHYTHM_OFFSET_DETECTION_STORE,
                |v| serde_wasm_bindgen::from_value(v).map(TrainingRecord::RhythmOffsetDetection),
                &mut skipped,
            )
            .await?,
        );
        all.extend(
            self.fetch_records_from_store(
                CONTINUOUS_RHYTHM_MATCHING_STORE,
                |v| serde_wasm_bindgen::from_value(v).map(TrainingRecord::ContinuousRhythmMatching),
                &mut skipped,
            )
            .await?,
        );

        if skipped > 0 {
            log::warn!("Skipped {skipped} malformed record(s) during hydration");
        }
        Ok(all)
    }

    /// Fetch all raw JsValues from a named object store, ordered by timestamp index.
    async fn fetch_jsvalues_from_store(
        &self,
        store_name: &str,
    ) -> Result<Vec<JsValue>, StorageError> {
        let transaction = self
            .db
            .transaction_with_str_and_mode(store_name, IdbTransactionMode::Readonly)
            .map_err(|e| StorageError::ReadFailed(format!("{e:?}")))?;

        let store = transaction
            .object_store(store_name)
            .map_err(|e| StorageError::ReadFailed(format!("{e:?}")))?;

        let index = store
            .index(TIMESTAMP_INDEX)
            .map_err(|e| StorageError::ReadFailed(format!("{e:?}")))?;

        let request = index
            .get_all()
            .map_err(|e| StorageError::ReadFailed(format!("{e:?}")))?;

        let result = idb_request_to_future(request)
            .await
            .map_err(|e| StorageError::ReadFailed(format!("{e:?}")))?;

        let array: js_sys::Array = result.unchecked_into();
        let mut values = Vec::with_capacity(array.length() as usize);

        for i in 0..array.length() {
            values.push(array.get(i));
        }

        Ok(values)
    }

    /// Delete all records from all registered object stores.
    pub async fn delete_all(&self) -> Result<(), StorageError> {
        let transaction = self
            .db
            .transaction_with_str_sequence_and_mode(
                &serde_wasm_bindgen::to_value(STORE_NAMES)
                    .map_err(|e| StorageError::DeleteFailed(format!("{e}")))?,
                IdbTransactionMode::Readwrite,
            )
            .map_err(|e| StorageError::DeleteFailed(format!("{e:?}")))?;

        for &name in STORE_NAMES {
            let store = transaction
                .object_store(name)
                .map_err(|e| StorageError::DeleteFailed(format!("{e:?}")))?;

            let request = store
                .clear()
                .map_err(|e| StorageError::DeleteFailed(format!("{e:?}")))?;

            idb_request_to_future(request)
                .await
                .map_err(|e| StorageError::DeleteFailed(format!("{e:?}")))?;
        }

        Ok(())
    }

    /// Atomically replace all stored records: clear every store and insert `records`
    /// within a single readwrite transaction. IndexedDB transactions are all-or-nothing,
    /// so if any clear/add fails the transaction aborts and no data changes — a failed
    /// import can no longer destroy the user's existing data (PEF-042).
    pub async fn replace_all_records(
        &self,
        records: &[TrainingRecord],
    ) -> Result<(), StorageError> {
        let store_names = serde_wasm_bindgen::to_value(STORE_NAMES)
            .map_err(|e| StorageError::WriteFailed(format!("{e}")))?;
        let transaction = self
            .db
            .transaction_with_str_sequence_and_mode(&store_names, IdbTransactionMode::Readwrite)
            .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?;

        // Clear every store first.
        for &name in STORE_NAMES {
            transaction
                .object_store(name)
                .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?
                .clear()
                .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?;
        }

        // Insert all imported records into their respective stores. Individual add()
        // requests are not awaited here: a request error bubbles to the transaction and
        // aborts it, which `idb_transaction_to_future` surfaces below.
        for record in records {
            let js_value = serialize_record(record)?;
            transaction
                .object_store(record.store_name())
                .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?
                .add(&js_value)
                .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?;
        }

        // Await atomic completion — commits on success, rolls back on any error/abort.
        idb_transaction_to_future(transaction)
            .await
            .map_err(|e| StorageError::WriteFailed(format!("{e:?}")))?;
        Ok(())
    }
}

/// Serialize a training record to a `JsValue` for storage, dispatched by variant.
fn serialize_record(record: &TrainingRecord) -> Result<JsValue, StorageError> {
    match record {
        TrainingRecord::PitchDiscrimination(r) => serde_wasm_bindgen::to_value(r),
        TrainingRecord::PitchMatching(r) => serde_wasm_bindgen::to_value(r),
        TrainingRecord::RhythmOffsetDetection(r) => serde_wasm_bindgen::to_value(r),
        TrainingRecord::ContinuousRhythmMatching(r) => serde_wasm_bindgen::to_value(r),
    }
    .map_err(|e| StorageError::WriteFailed(format!("Serialization: {e}")))
}

/// Await an IDB transaction's atomic completion: resolves on `complete`, rejects on
/// `error`/`abort`. The `unwrap()`s mirror `idb_request_to_future` — resolve/reject
/// `call` only fails on JS engine-level errors, and a Result cannot be returned from
/// a JS event closure.
async fn idb_transaction_to_future(tx: web_sys::IdbTransaction) -> Result<(), JsValue> {
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let reject_abort = reject.clone();
        let on_complete = Closure::once(move |_event: web_sys::Event| {
            resolve.call0(&JsValue::NULL).unwrap();
        });
        let on_error = Closure::once(move |_event: web_sys::Event| {
            reject
                .call1(&JsValue::NULL, &JsValue::from_str("transaction failed"))
                .unwrap();
        });
        let on_abort = Closure::once(move |_event: web_sys::Event| {
            reject_abort
                .call1(&JsValue::NULL, &JsValue::from_str("transaction aborted"))
                .unwrap();
        });

        tx.set_oncomplete(Some(on_complete.as_ref().unchecked_ref()));
        tx.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        tx.set_onabort(Some(on_abort.as_ref().unchecked_ref()));
        on_complete.forget();
        on_error.forget();
        on_abort.forget();
    });

    JsFuture::from(promise).await.map(|_| ())
}

/// Convert an IDB request into a Rust future via a JS Promise wrapper.
/// unwrap()s in the closures below are for browser-guaranteed invariants:
/// event.target() is always the IdbRequest, and resolve/reject.call1() only fails
/// on JS engine-level failures. Returning Result is not possible from JS closures.
async fn idb_request_to_future(request: IdbRequest) -> Result<JsValue, JsValue> {
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let on_success = Closure::once(move |event: web_sys::Event| {
            let target: IdbRequest = event.target().unwrap().unchecked_into();
            let result = target.result().unwrap_or(JsValue::UNDEFINED);
            resolve.call1(&JsValue::NULL, &result).unwrap();
        });

        let on_error = Closure::once(move |event: web_sys::Event| {
            let target: IdbRequest = event.target().unwrap().unchecked_into();
            let error = target.error().unwrap_or(None);
            let err_val = error
                .map(|e| JsValue::from_str(&e.message()))
                .unwrap_or(JsValue::from_str("Unknown IDB error"));
            reject.call1(&JsValue::NULL, &err_val).unwrap();
        });

        request.set_onsuccess(Some(on_success.as_ref().unchecked_ref()));
        request.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        on_success.forget();
        on_error.forget();
    });

    JsFuture::from(promise).await
}
