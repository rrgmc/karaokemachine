/// `MainActivity.nativeOpen(String)`, called on the shell's staging thread.
///
/// Any thread, and before `SDL_Init` too: the path waits in the queue. Nothing panics across the
/// JNI boundary, because `with_env` catches.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the JVM looks up by name; the body reads one string"
)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_rrgmc_karaokemachine_MainActivity_nativeOpen<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    path: jni::objects::JString<'local>,
) {
    let read = env
        .with_env(|env| -> Result<String, jni::errors::Error> { path.try_to_string(env) })
        .into_outcome();
    match read {
        jni::Outcome::Ok(path) => super::open_package(path),
        jni::Outcome::Err(error) => {
            tracing::warn!(%error, "could not read the path of an opened document");
        }
        jni::Outcome::Panic(_) => tracing::error!("reading an opened document's path panicked"),
    }
}

/// `MainActivity.nativeOpenSongs()`, called by the Android phone and headset shells.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the JVM looks up by name; the body touches no raw pointers"
)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_rrgmc_karaokemachine_MainActivity_nativeOpenSongs<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
) {
    super::open_songs();
}

/// `MainActivity.nativeTakeShellAction()`, polled by `PhoneShell` to trigger native install/setup.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the JVM looks up by name; the body touches no raw pointers"
)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_rrgmc_karaokemachine_MainActivity_nativeTakeShellAction<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
) -> jni::sys::jint {
    super::take_shell_action()
}
