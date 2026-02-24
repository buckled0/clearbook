mod auth;
mod db;
mod ipc;
mod splash;

use std::sync::Arc;

use tao::{
    dpi::LogicalSize,
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

#[derive(Debug)]
enum UserEvent {
    EvalScript(String),
}

fn main() {
    // ── 1. Splash screen — shown immediately, before auth blocks the thread ──
    //    The icon fills the screen over the dark navy background while the
    //    Touch ID / password sheet animates in on top.
    let splash = splash::SplashScreen::show();

    // ── 2. Authenticate — blocks until success, cancel, or failure ───────────
    if let Err(reason) = auth::authenticate() {
        eprintln!("Authentication failed: {reason}");
        std::process::exit(1);
    }

    // ── 3. Initialise database ───────────────────────────────────────────────
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to build Tokio runtime");

    let db = Arc::new(
        rt.block_on(db::init()).expect("Failed to initialise database"),
    );

    // ── 4. Build the main event loop + window ────────────────────────────────
    let event_loop: EventLoop<UserEvent> = EventLoopBuilder::<UserEvent>::with_user_event()
        .build();
    let proxy: EventLoopProxy<UserEvent> = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("Clearbook — Contractor Finance")
        .with_inner_size(LogicalSize::new(1200_u32, 820_u32))
        .with_min_inner_size(LogicalSize::new(800_u32, 600_u32))
        .build(&event_loop)
        .expect("Failed to create window");

    let html = include_str!("../frontend/index.html");

    let db_ipc    = Arc::clone(&db);
    let proxy_ipc = proxy.clone();

    let builder = WebViewBuilder::new(&window)
        .with_html(html)
        .with_devtools(cfg!(debug_assertions))
        .with_ipc_handler(move |raw: String| {
            let db    = Arc::clone(&db_ipc);
            let proxy = proxy_ipc.clone();
            rt.spawn(async move {
                let js = ipc::handle(&db, &raw).await;
                let _ = proxy.send_event(UserEvent::EvalScript(js));
            });
        });

    #[cfg(not(target_os = "linux"))]
    let webview = builder.build().expect("Failed to build WebView");

    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder
            .build_gtk(window.default_vbox().unwrap())
            .expect("Failed to build WebView (GTK)")
    };

    // ── 5. Dismiss splash with a fade once the main window is ready ──────────
    splash.close();

    // ── 6. Run ───────────────────────────────────────────────────────────────
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::NewEvents(StartCause::Init) => {
                println!("Clearbook running — DB: {}", db::db_path().display());
            }
            Event::UserEvent(UserEvent::EvalScript(js)) => {
                webview.evaluate_script(&js).ok();
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
