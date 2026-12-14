pub mod account_store;
mod app_css;
pub mod app_ui;
pub mod assessment;
pub mod billing;
pub mod content;
pub mod entitlement;
pub mod export;
pub mod license;
pub mod server;
pub mod ui_charts;
mod web_css;
pub mod web_ui;

pub use server::{
    account_repository, run_desktop_server, set_data_root, start_embedded_server,
    start_ephemeral_test_server, start_ephemeral_test_server_with_config,
};

pub(crate) mod c_bridge {
    use super::server::{clear_native_store_entitlement, sync_native_store_entitlement};
    use super::start_embedded_server;
    use std::ffi::CStr;
    use std::os::raw::{c_char, c_int};
    use std::path::PathBuf;

    unsafe fn cstr_to_string(ptr: *const c_char) -> Option<String> {
        if ptr.is_null() {
            return None;
        }
        CStr::from_ptr(ptr).to_str().ok().map(str::to_string)
    }

    #[no_mangle]
    pub extern "C" fn mbti_start_server(data_dir: *const c_char) -> c_int {
        std::panic::catch_unwind(|| {
            let Some(data_dir) = (unsafe { cstr_to_string(data_dir) }) else {
                return -1;
            };
            match start_embedded_server(PathBuf::from(data_dir)) {
                Ok(port) => c_int::from(port),
                Err(_) => -2,
            }
        })
        .unwrap_or(-3)
    }

    #[no_mangle]
    pub extern "C" fn mbti_stop_server() {
        // iOS and Android own the process lifetime. The embedded listener stays
        // up across view reconstruction and is released with the process.
    }

    #[no_mangle]
    pub extern "C" fn mbti_sync_entitlement(
        provider: *const c_char,
        plan_code: *const c_char,
        product_id: *const c_char,
        receipt_ref: *const c_char,
        purchased_at: i64,
        expires_at: i64,
        auto_renew: c_int,
    ) -> c_int {
        std::panic::catch_unwind(|| {
            let Some(provider) = (unsafe { cstr_to_string(provider) }) else {
                return -1;
            };
            let Some(plan_code) = (unsafe { cstr_to_string(plan_code) }) else {
                return -1;
            };
            let Some(product_id) = (unsafe { cstr_to_string(product_id) }) else {
                return -1;
            };
            let Some(receipt_ref) = (unsafe { cstr_to_string(receipt_ref) }) else {
                return -1;
            };
            let exp = if expires_at > 0 {
                Some(expires_at)
            } else {
                None
            };
            match sync_native_store_entitlement(
                &provider,
                &plan_code,
                &product_id,
                &receipt_ref,
                purchased_at,
                exp,
                auto_renew != 0,
            ) {
                Ok(()) => 0,
                Err(_) => -2,
            }
        })
        .unwrap_or(-3)
    }

    #[no_mangle]
    pub extern "C" fn mbti_clear_store_entitlement(
        provider: *const c_char,
        reason: *const c_char,
    ) -> c_int {
        std::panic::catch_unwind(|| {
            let Some(provider) = (unsafe { cstr_to_string(provider) }) else {
                return -1;
            };
            let reason = (unsafe { cstr_to_string(reason) })
                .unwrap_or_else(|| "应用商店无有效已购项目".to_string());
            match clear_native_store_entitlement(&provider, &reason) {
                Ok(()) => 0,
                Err(_) => -2,
            }
        })
        .unwrap_or(-3)
    }
}

#[cfg(target_os = "android")]
mod android_bridge {
    use super::export::build_pdf;
    use super::server::{clear_native_store_entitlement, sync_native_store_entitlement};
    use super::start_embedded_server;
    use jni::objects::{JClass, JString};
    use jni::sys::{jboolean, jint, jlong};
    use jni::JNIEnv;
    use std::path::PathBuf;

    fn jstring_to_string(env: &mut JNIEnv<'_>, value: &JString<'_>) -> Option<String> {
        env.get_string(value).ok().map(String::from)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_startServer(
        mut env: JNIEnv<'_>,
        _class: JClass<'_>,
        data_dir: JString<'_>,
    ) -> jint {
        let Some(data_dir) = jstring_to_string(&mut env, &data_dir) else {
            return -1;
        };
        match start_embedded_server(PathBuf::from(data_dir)) {
            Ok(port) => jint::from(port),
            Err(_) => -2,
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_stopServer(
        _env: JNIEnv<'_>,
        _class: JClass<'_>,
    ) {
        // Android owns the process lifetime. Activity recreation intentionally keeps
        // the embedded server alive; process teardown releases the listener.
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_verifyPdfExport(
        _env: JNIEnv<'_>,
        _class: JClass<'_>,
    ) -> jint {
        std::panic::catch_unwind(|| {
            let lines = vec![
                "MBTI Android PDF 验证".to_string(),
                "INTP · 逻辑学家".to_string(),
                "职业、学习、爱情、生活、交友与个人成长".to_string(),
            ];
            build_pdf(&lines).len().try_into().unwrap_or(jint::MAX)
        })
        .unwrap_or(-1)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_syncEntitlement(
        mut env: JNIEnv<'_>,
        _class: JClass<'_>,
        provider: JString<'_>,
        plan_code: JString<'_>,
        product_id: JString<'_>,
        receipt_ref: JString<'_>,
        purchased_at: jlong,
        expires_at: jlong,
        auto_renew: jboolean,
    ) -> jint {
        let Some(provider) = jstring_to_string(&mut env, &provider) else {
            return -1;
        };
        let Some(plan_code) = jstring_to_string(&mut env, &plan_code) else {
            return -1;
        };
        let Some(product_id) = jstring_to_string(&mut env, &product_id) else {
            return -1;
        };
        let Some(receipt_ref) = jstring_to_string(&mut env, &receipt_ref) else {
            return -1;
        };
        let exp = if expires_at > 0 {
            Some(expires_at as i64)
        } else {
            None
        };
        match sync_native_store_entitlement(
            &provider,
            &plan_code,
            &product_id,
            &receipt_ref,
            purchased_at as i64,
            exp,
            auto_renew != 0,
        ) {
            Ok(()) => 0,
            Err(_) => -2,
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_clearStoreEntitlement(
        mut env: JNIEnv<'_>,
        _class: JClass<'_>,
        provider: JString<'_>,
        reason: JString<'_>,
    ) -> jint {
        let Some(provider) = jstring_to_string(&mut env, &provider) else {
            return -1;
        };
        let reason = jstring_to_string(&mut env, &reason)
            .unwrap_or_else(|| "Google Play 无有效已购项目".to_string());
        match clear_native_store_entitlement(&provider, &reason) {
            Ok(()) => 0,
            Err(_) => -2,
        }
    }
}
