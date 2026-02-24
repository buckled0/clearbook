/// macOS biometric / password authentication using LocalAuthentication.framework.
///
/// Calls `LAContext.evaluatePolicy(_:localizedReason:reply:)` with
/// `LAPolicyDeviceOwnerAuthentication` — this tries Touch ID / Face ID first,
/// then falls back to the macOS login password automatically if biometrics
/// fail or are unavailable.
///
/// Returns `Ok(())` on success, `Err(String)` if the user cancels or auth fails.
#[cfg(target_os = "macos")]
pub fn authenticate() -> Result<(), String> {
    use std::sync::{Arc, Mutex, Condvar};
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use objc2::msg_send;
    use objc2_foundation::NSString;

    // Result shared between the reply block and this thread.
    let outcome: Arc<(Mutex<Option<Result<(), String>>>, Condvar)> =
        Arc::new((Mutex::new(None), Condvar::new()));
    let outcome_block = Arc::clone(&outcome);

    unsafe {
        // ── Allocate LAContext ────────────────────────────────────────────────
        let la_context_class = AnyClass::get("LAContext")
            .expect("LAContext class not found — add LocalAuthentication.framework to your .app");

        let ctx: *mut AnyObject = msg_send![la_context_class, new];

        // ── Reason string shown in the Touch ID / password sheet ─────────────
        let reason = NSString::from_str("Unlock Clearbook to access your financial data.");

        // LAPolicyDeviceOwnerAuthentication = 2
        // (tries biometrics first, falls back to password automatically)
        let policy: i64 = 2;

        // ── Build the reply block ─────────────────────────────────────────────
        // The Objective-C signature is: void (^)(BOOL success, NSError *error)
        // We use a closure captured into a raw block via the `block2` API that
        // objc2 pulls in transitively.
        let outcome_c = Arc::clone(&outcome_block);
        let reply: block2::RcBlock<dyn Fn(Bool, *mut AnyObject)> = block2::RcBlock::new(move |success: Bool, _error: *mut AnyObject| {
            let result = if success.as_bool() {
                Ok(())
            } else {
                Err("Authentication failed or was cancelled.".to_string())
            };
            let (lock, cvar) = &*outcome_c;
            let mut guard = lock.lock().unwrap();
            *guard = Some(result);
            cvar.notify_one();
        });

        // ── Call evaluatePolicy:localizedReason:reply: ────────────────────────
        let _: () = msg_send![
            ctx,
            evaluatePolicy: policy,
            localizedReason: &*reason,
            reply: &*reply,
        ];
    }

    // ── Wait for the reply block to fire ─────────────────────────────────────
    let (lock, cvar) = &*outcome;
    let mut guard = lock.lock().unwrap();
    loop {
        if guard.is_some() {
            break;
        }
        guard = cvar.wait(guard).unwrap();
    }

    guard.take().unwrap()
}

/// On non-macOS platforms this is a no-op (always succeeds).
#[cfg(not(target_os = "macos"))]
pub fn authenticate() -> Result<(), String> {
    Ok(())
}
