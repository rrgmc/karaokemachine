/// `MainActivity.nativeInstalledBy(String)`, called on the main thread before SDL starts the machine.
///
/// `null` is ordinary: a copy installed over a cable names no installer. Nothing panics across the
/// JNI boundary, because `with_env` catches.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the JVM looks up by name; the body reads one string"
)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_rrgmc_karaokemachine_MainActivity_nativeInstalledBy<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    installer: jni::objects::JString<'local>,
) {
    let read = env
        .with_env(|env| -> Result<Option<String>, jni::errors::Error> {
            if installer.is_null() {
                return Ok(None);
            }
            installer.try_to_string(env).map(Some)
        })
        .into_outcome();
    match read {
        jni::Outcome::Ok(installer) => super::installed_by(installer.as_deref()),
        jni::Outcome::Err(error) => {
            tracing::warn!(%error, "could not read who installed this app");
        }
        jni::Outcome::Panic(_) => tracing::error!("reading who installed this app panicked"),
    }
}
