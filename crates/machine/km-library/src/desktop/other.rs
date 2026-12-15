//! Windows: a start at sign-in says so on its command line, and the setup asks the question.
//!
//! The `Run` value carries `--background`, so there is nothing to detect here; and the Windows
//! setup's **Start the song library when I sign in** task is where the question is asked, ticked by
//! default, so the first start asks nothing.

/// Never: `--background` is how a Windows start at sign-in says so.
pub fn launched_at_sign_in() -> bool {
    false
}

/// Nothing to ask: the setup asked.
pub fn ask_about_sign_in() -> Option<bool> {
    None
}
