//! Native macOS splash screen shown during authentication and DB initialisation.

// ── Geometry structs with objc2::Encode derived ───────────────────────────────
#[cfg(target_os = "macos")]
mod mac {
    use objc2::encode::{Encode, Encoding, RefEncode};

    #[repr(C)]
    #[derive(Copy, Clone, Debug)]
    pub struct NSPoint { pub x: f64, pub y: f64 }

    #[repr(C)]
    #[derive(Copy, Clone, Debug)]
    pub struct NSSize { pub width: f64, pub height: f64 }

    #[repr(C)]
    #[derive(Copy, Clone, Debug)]
    pub struct NSRect { pub origin: NSPoint, pub size: NSSize }

    // objc2 requires Encode to be able to pass/return these from msg_send!
    unsafe impl Encode for NSPoint {
        const ENCODING: Encoding = Encoding::Struct(
            "CGPoint",
            &[f64::ENCODING, f64::ENCODING],
        );
    }
    unsafe impl Encode for NSSize {
        const ENCODING: Encoding = Encoding::Struct(
            "CGSize",
            &[f64::ENCODING, f64::ENCODING],
        );
    }
    unsafe impl Encode for NSRect {
        const ENCODING: Encoding = Encoding::Struct(
            "CGRect",
            &[NSPoint::ENCODING, NSSize::ENCODING],
        );
    }
    unsafe impl RefEncode for NSPoint { const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING); }
    unsafe impl RefEncode for NSSize  { const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING); }
    unsafe impl RefEncode for NSRect  { const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING); }
}

// ── SplashScreen ─────────────────────────────────────────────────────────────

#[cfg(target_os = "macos")]
pub struct SplashScreen {
    window: *mut objc2::runtime::AnyObject,
}

#[cfg(target_os = "macos")]
unsafe impl Send for SplashScreen {}

#[cfg(target_os = "macos")]
impl SplashScreen {
    pub fn show() -> Self {
        use objc2::runtime::{AnyClass, AnyObject};
        use objc2::msg_send;
        use mac::*;

        unsafe {
            // Ensure NSApplication exists before creating any windows
            let app_cls = AnyClass::get("NSApplication").unwrap();
            let app: *mut AnyObject = msg_send![app_cls, sharedApplication];
            let _: bool = msg_send![app, setActivationPolicy: 0i64];
            let _: () = msg_send![app, activateIgnoringOtherApps: true];

            // Get screen dimensions
            let screen_cls = AnyClass::get("NSScreen").unwrap();
            let main_screen: *mut AnyObject = msg_send![screen_cls, mainScreen];
            let screen_frame: NSRect = msg_send![main_screen, frame];

            // Borderless full-screen window
            // NSWindowStyleMaskBorderless=0, NSBackingStoreBuffered=2
            let win_cls = AnyClass::get("NSWindow").unwrap();
            let win: *mut AnyObject = msg_send![win_cls, alloc];
            let win: *mut AnyObject = msg_send![
                win,
                initWithContentRect: screen_frame,
                styleMask: 0usize,
                backing:   2usize,
                defer:     false,
            ];

            // Navy background matching icon (#0f1420)
            let color_cls = AnyClass::get("NSColor").unwrap();
            let bg: *mut AnyObject = msg_send![
                color_cls,
                colorWithSRGBRed: (15.0_f64 / 255.0),
                green:            (20.0_f64 / 255.0),
                blue:             (32.0_f64 / 255.0),
                alpha:            1.0_f64,
            ];
            let _: () = msg_send![win, setBackgroundColor: bg];
            let _: () = msg_send![win, setLevel: 3i64]; // NSFloatingWindowLevel
            let _: () = msg_send![win, setOpaque: true];
            let _: () = msg_send![win, setHasShadow: false];

            // Icon view
            let icon_view = Self::build_icon_view(screen_frame);
            let content: *mut AnyObject = msg_send![win, contentView];
            let _: () = msg_send![content, addSubview: icon_view];

            // Status label
            let label = Self::build_label(screen_frame);
            let _: () = msg_send![content, addSubview: label];

            let _: () = msg_send![win, makeKeyAndOrderFront: std::ptr::null::<AnyObject>()];

            Self::pump_runloop(0.06);

            SplashScreen { window: win }
        }
    }

    pub fn close(self) {
        use objc2::runtime::{AnyClass, AnyObject};
        use objc2::msg_send;

        unsafe {
            let win = self.window;

            let ctx_cls = AnyClass::get("NSAnimationContext").unwrap();
            let _: () = msg_send![ctx_cls, beginGrouping];
            let ctx: *mut AnyObject = msg_send![ctx_cls, currentContext];
            let _: () = msg_send![ctx, setDuration: 0.35_f64];
            let animator: *mut AnyObject = msg_send![win, animator];
            let _: () = msg_send![animator, setAlphaValue: 0.0_f64];
            let _: () = msg_send![ctx_cls, endGrouping];

            Self::pump_runloop(0.42);
            let _: () = msg_send![win, close];
        }
    }

    unsafe fn pump_runloop(secs: f64) {
        use objc2::runtime::{AnyClass, AnyObject};
        use objc2::msg_send;

        let rl_cls = AnyClass::get("NSRunLoop").unwrap();
        let rl: *mut AnyObject = msg_send![rl_cls, mainRunLoop];
        let date_cls = AnyClass::get("NSDate").unwrap();
        let until: *mut AnyObject = msg_send![date_cls, dateWithTimeIntervalSinceNow: secs];
        let _: () = msg_send![rl, runUntilDate: until];
    }

    unsafe fn build_icon_view(screen: mac::NSRect) -> *mut objc2::runtime::AnyObject {
        use objc2::runtime::{AnyClass, AnyObject};
        use objc2::msg_send;
        use mac::*;

        let size: f64 = 240.0;
        let x = (screen.size.width  - size) / 2.0;
        let y = (screen.size.height - size) / 2.0 + 40.0;
        let rect = NSRect {
            origin: NSPoint { x, y },
            size:   NSSize  { width: size, height: size },
        };

        let image = Self::load_icon(size);

        let iv_cls = AnyClass::get("NSImageView").unwrap();
        let iv: *mut AnyObject = msg_send![iv_cls, alloc];
        let iv: *mut AnyObject = msg_send![iv, initWithFrame: rect];
        let _: () = msg_send![iv, setImage: image];
        let _: () = msg_send![iv, setImageScaling: 2usize]; // NSImageScaleProportionallyUpOrDown
        let _: () = msg_send![iv, setWantsLayer: true];
        let layer: *mut AnyObject = msg_send![iv, layer];
        let _: () = msg_send![layer, setCornerRadius: size * 0.2237_f64];
        let _: () = msg_send![layer, setMasksToBounds: true];
        iv
    }

    unsafe fn build_label(screen: mac::NSRect) -> *mut objc2::runtime::AnyObject {
        use objc2::runtime::{AnyClass, AnyObject};
        use objc2::msg_send;
        use mac::*;

        let w = 400.0_f64;
        let h = 28.0_f64;
        let x = (screen.size.width - w) / 2.0;
        let y = screen.size.height / 2.0 - 80.0 - h - 20.0;
        let rect = NSRect { origin: NSPoint { x, y }, size: NSSize { width: w, height: h } };

        let tf_cls = AnyClass::get("NSTextField").unwrap();
        let tf: *mut AnyObject = msg_send![tf_cls, alloc];
        let tf: *mut AnyObject = msg_send![tf, initWithFrame: rect];
        let _: () = msg_send![tf, setBezeled: false];
        let _: () = msg_send![tf, setDrawsBackground: false];
        let _: () = msg_send![tf, setEditable: false];
        let _: () = msg_send![tf, setSelectable: false];
        let _: () = msg_send![tf, setAlignment: 1i64]; // NSTextAlignmentCenter

        let color_cls = AnyClass::get("NSColor").unwrap();
        let amber: *mut AnyObject = msg_send![
            color_cls,
            colorWithSRGBRed: (240.0_f64 / 255.0),
            green:            (165.0_f64 / 255.0),
            blue:             0.0_f64,
            alpha:            0.6_f64,
        ];
        let _: () = msg_send![tf, setTextColor: amber];

        let font_cls = AnyClass::get("NSFont").unwrap();
        let font: *mut AnyObject = msg_send![font_cls, systemFontOfSize: 13.0_f64];
        let _: () = msg_send![tf, setFont: font];

        // "Authenticating…" — UTF-8 encoded ellipsis
        let str_cls = AnyClass::get("NSString").unwrap();
        let bytes = b"Authenticating\xe2\x80\xa6\0"; // UTF-8 ellipsis + null
        let text: *mut AnyObject = msg_send![str_cls,
            stringWithUTF8String: bytes.as_ptr()];
        let _: () = msg_send![tf, setStringValue: text];
        tf
    }

    unsafe fn load_icon(fallback_size: f64) -> *mut objc2::runtime::AnyObject {
        use objc2::runtime::{AnyClass, AnyObject};
        use objc2::msg_send;

        let str_cls    = AnyClass::get("NSString").unwrap();
        let bundle_cls = AnyClass::get("NSBundle").unwrap();
        let image_cls  = AnyClass::get("NSImage").unwrap();

        // 1. .app bundle Resources/icon.png
        let bundle: *mut AnyObject = msg_send![bundle_cls, mainBundle];
        let name: *mut AnyObject   = msg_send![str_cls, stringWithUTF8String: b"icon\0".as_ptr()];
        let ext:  *mut AnyObject   = msg_send![str_cls, stringWithUTF8String: b"png\0".as_ptr()];
        let bundle_path: *mut AnyObject = msg_send![bundle, pathForResource: name, ofType: ext];

        let path: *mut AnyObject = if !bundle_path.is_null() {
            bundle_path
        } else {
            // 2. Dev fallback: assets/icon.png next to the binary
            msg_send![str_cls, stringWithUTF8String: b"assets/icon.png\0".as_ptr()]
        };

        let img: *mut AnyObject = msg_send![image_cls, alloc];
        let img: *mut AnyObject = msg_send![img, initWithContentsOfFile: path];

        if !img.is_null() {
            img
        } else {
            Self::amber_placeholder(fallback_size)
        }
    }

    unsafe fn amber_placeholder(size: f64) -> *mut objc2::runtime::AnyObject {
        use objc2::runtime::{AnyClass, AnyObject};
        use objc2::msg_send;
        use mac::*;

        let sz  = NSSize { width: size, height: size };
        let img_cls = AnyClass::get("NSImage").unwrap();
        let img: *mut AnyObject = msg_send![img_cls, alloc];
        let img: *mut AnyObject = msg_send![img, initWithSize: sz];
        let _: () = msg_send![img, lockFocus];
        let color_cls = AnyClass::get("NSColor").unwrap();
        let amber: *mut AnyObject = msg_send![
            color_cls,
            colorWithSRGBRed: (240.0_f64 / 255.0),
            green:            (165.0_f64 / 255.0),
            blue:             0.0_f64,
            alpha:            1.0_f64,
        ];
        let _: () = msg_send![amber, setFill];
        let bez_cls = AnyClass::get("NSBezierPath").unwrap();
        let r = NSRect { origin: NSPoint { x: 0.0, y: 0.0 }, size: sz };
        let _: () = msg_send![bez_cls, fillRect: r];
        let _: () = msg_send![img, unlockFocus];
        img
    }
}

// ── No-op for non-macOS ───────────────────────────────────────────────────────
#[cfg(not(target_os = "macos"))]
pub struct SplashScreen;

#[cfg(not(target_os = "macos"))]
impl SplashScreen {
    pub fn show() -> Self { SplashScreen }
    pub fn close(self) {}
}
