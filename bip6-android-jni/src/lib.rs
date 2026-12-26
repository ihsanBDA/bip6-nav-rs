use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean};

static SERVER_STARTED: OnceLock<AtomicBool> = OnceLock::new();

fn started_flag() -> &'static AtomicBool {
    SERVER_STARTED.get_or_init(|| AtomicBool::new(false))
}

/// Start the embedded `bip6-nav-core` Axum server on `127.0.0.1:8765` (idempotent).
#[unsafe(no_mangle)]
pub extern "system" fn Java_id_bip6_nav_RustCoreBridge_nativeStartServer(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    mbtiles_path: JString<'_>,
) -> jboolean {
    let flag = started_flag();
    if flag.swap(true, Ordering::SeqCst) {
        return JNI_TRUE;
    }

    let db_path: Option<PathBuf> = env
        .get_string(&mbtiles_path)
        .ok()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);

    let bind: SocketAddr = match "127.0.0.1:8765".parse() {
        Ok(addr) => addr,
        Err(_) => {
            flag.store(false, Ordering::SeqCst);
            return JNI_FALSE;
        }
    };

    let spawned = std::thread::Builder::new()
        .name("bip6-rust-server".to_string())
        .spawn(move || {
            if let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                && let Err(_e) = rt.block_on(bip6_nav_core::server::run_server(bind, db_path, None))
            {
                started_flag().store(false, Ordering::SeqCst);
            }
        });

    if spawned.is_ok() {
        JNI_TRUE
    } else {
        flag.store(false, Ordering::SeqCst);
        JNI_FALSE
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_id_bip6_nav_RustCoreBridge_nativeIsRunning(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jboolean {
    if started_flag().load(Ordering::SeqCst) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}
