// #876. A harness-free executable so the AppKit calls run on the main thread.
#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    use accesskit::{ActionHandler, ActionRequest, ActivationHandler, TreeUpdate};
    use accesskit_macos::SubclassingAdapter;
    use objc::{class, msg_send, sel, sel_impl, runtime::Object};
    use std::ffi::c_void;

    struct Handler;
    impl ActivationHandler for Handler {
        fn request_initial_tree(&mut self) -> Option<TreeUpdate> { None }
    }
    impl ActionHandler for Handler {
        fn do_action(&mut self, _: ActionRequest) {}
    }

    // AppKit's Touch Bar finder observes nextResponder, then removes its
    // observation one display cycle after the window's adapter has gone away.
    unsafe {
        let pool: *mut Object = msg_send![class!(NSAutoreleasePool), new];
        let view: *mut Object = msg_send![class!(NSView), new];
        let observer: *mut Object = msg_send![class!(NSObject), new];
        let path: *mut Object = msg_send![class!(NSString), stringWithUTF8String: c"nextResponder".as_ptr()];
        assert!(!view.is_null() && !observer.is_null() && !path.is_null());
        let original = (*view).class();
        let install = || SubclassingAdapter::new(view.cast(), Handler, Handler);
        drop(install());
        assert_eq!((*view).class(), original);
        for _ in 0..3 {
            let adapter = install();
            let base = (*view).class();
            let _: () = msg_send![view, addObserver:observer forKeyPath:path options:0usize context:std::ptr::null_mut::<c_void>()];
            let observed = (*view).class();
            assert_ne!(base, observed);
            drop(adapter);
            assert_eq!((*view).class(), observed, "adapter teardown displaced AppKit's KVO subclass");
            // A late AppKit accessibility query must fall through to NSView
            // without the adapter's associated object, while KVO is still live.
            let _: *mut Object = msg_send![view, accessibilityChildren];
            let _: *mut Object = msg_send![view, accessibilityFocusedUIElement];
            assert_eq!((*view).class(), observed);
            let second = install();
            assert_eq!((*view).class(), observed);
            // The crash reports show AppKit removing a specific registration by context.
            // Keep the original observation alive as a second registration comes and goes.
            let mut token = 0u8;
            let context = (&raw mut token).cast::<c_void>();
            let _: () = msg_send![view, addObserver:observer forKeyPath:path options:0usize context:context];
            drop(second);
            let _: () = msg_send![view, removeObserver:observer forKeyPath:path context:context];
            assert_eq!((*view).class(), observed);
            let _: () = msg_send![view, removeObserver:observer forKeyPath:path];
        }
        let _: () = msg_send![observer, release];
        let _: () = msg_send![view, release];
        let _: () = msg_send![pool, drain];
    }
}
