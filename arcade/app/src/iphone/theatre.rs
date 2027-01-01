//! The app and its window, as iOS starts them, hides them and shows them again.
use super::stage::Stage;
use objc2::rc::{Allocated, Retained};
use objc2::{
    ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class,
    msg_send,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString};
use objc2_ui_kit::{
    UIApplication, UIApplicationDelegate, UIRectEdge, UIResponder, UIScene,
    UISceneConnectionOptions, UISceneDelegate, UISceneSession,
    UIViewController, UIWindow, UIWindowScene, UIWindowSceneDelegate,
};
use std::cell::RefCell;

/// Runs the app. iOS never lets it return.
pub fn run() -> ! {
    let main_thread =
        MainThreadMarker::new().expect("a program starts on its main thread");
    // `Info.plist` names this class, and iOS looks for it by its name.
    let _ = Theatre::class();
    UIApplication::main(
        None,
        Some(&NSString::from_class(App::class())),
        main_thread,
    )
}

define_class!(
    /// The app has nothing to do itself: its one theatre does it all.
    // SAFETY: a responder asks nothing of its subclasses, and this one has no
    // `Drop`.
    #[unsafe(super(UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "StruthioApp"]
    struct App;

    // SAFETY: there is nothing to it.
    unsafe impl NSObjectProtocol for App {}

    // SAFETY: every method of it may be left out.
    unsafe impl UIApplicationDelegate for App {}
);

/// What a theatre holds from the start to the end.
struct Performance {
    window: Retained<UIWindow>,
    stage: Retained<Stage>,
}

define_class!(
    /// What iOS calls a scene: a window of the app, which comes and goes.
    // SAFETY: a responder asks nothing of its subclasses, and this one has no
    // `Drop`.
    #[unsafe(super(UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "StruthioScene"]
    #[ivars = RefCell<Option<Performance>>]
    struct Theatre;

    impl Theatre {
        #[unsafe(method_id(init))]
        fn init(this: Allocated<Self>) -> Retained<Self> {
            let this = this.set_ivars(RefCell::new(None));
            // SAFETY: that is how a responder is made.
            unsafe { msg_send![super(this), init] }
        }
    }

    // SAFETY: there is nothing to it.
    unsafe impl NSObjectProtocol for Theatre {}

    // SAFETY: the methods are named and typed as Apple documents them.
    unsafe impl UISceneDelegate for Theatre {
        #[unsafe(method(scene:willConnectToSession:options:))]
        fn starts(
            &self,
            scene: &UIScene,
            _session: &UISceneSession,
            _options: &UISceneConnectionOptions,
        ) {
            let Some(scene) = scene.downcast_ref::<UIWindowScene>() else {
                return;
            };
            let main_thread = self.mtm();
            let window = UIWindow::alloc(main_thread);
            let window = UIWindow::initWithWindowScene(window, scene);
            let controller = Controller::new(main_thread);
            let stage = Stage::new(&controller, main_thread);
            controller.setView(Some(&stage));
            window.setRootViewController(Some(&controller));
            window.makeKeyAndVisible();
            stage.becomeFirstResponder();
            *self.ivars().borrow_mut() = Some(Performance { window, stage });
        }

        #[unsafe(method(sceneWillEnterForeground:))]
        fn can_be_seen(&self, _scene: &UIScene) {
            self.with_the_stage(Stage::wake);
        }

        #[unsafe(method(sceneDidBecomeActive:))]
        fn is_in_front(&self, _scene: &UIScene) {
            self.with_the_stage(Stage::look_back);
        }

        #[unsafe(method(sceneWillResignActive:))]
        fn is_left(&self, _scene: &UIScene) {
            self.with_the_stage(Stage::look_away);
        }

        #[unsafe(method(sceneDidEnterBackground:))]
        fn is_hidden(&self, _scene: &UIScene) {
            self.with_the_stage(Stage::rest);
        }

        #[unsafe(method(sceneDidDisconnect:))]
        fn ends(&self, _scene: &UIScene) {
            if let Some(Performance { window, stage }) = self.ivars().take() {
                stage.strike();
                window.setRootViewController(None);
            }
        }
    }

    // SAFETY: every method of it may be left out.
    unsafe impl UIWindowSceneDelegate for Theatre {}
);

impl Theatre {
    fn with_the_stage(&self, act: impl FnOnce(&Stage)) {
        // iOS may call again before it returns from a call: nothing is borrowed
        // meanwhile.
        let stage = self.ivars().borrow().as_ref().map(|on| on.stage.clone());
        if let Some(stage) = stage {
            act(&stage);
        }
    }
}

define_class!(
    /// What the game wants of the screen: all of it.
    // SAFETY: the methods below are there to be overridden, and this class has
    // no `Drop`.
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "StruthioController"]
    struct Controller;

    impl Controller {
        #[unsafe(method(prefersStatusBarHidden))]
        fn needs_no_status_bar(&self) -> bool {
            true
        }

        /// The thumbs work near the lower edge, where a swipe would leave the
        /// game: that now takes two. (An indicator that hides by itself looks
        /// better, but where it does so iOS no longer asks about the edges.)
        #[unsafe(method(preferredScreenEdgesDeferringSystemGestures))]
        fn edges_for_the_game(&self) -> UIRectEdge {
            UIRectEdge::All
        }
    }
);

impl Controller {
    fn new(main_thread: MainThreadMarker) -> Retained<Controller> {
        // SAFETY: that is how a view controller is made.
        unsafe { msg_send![Controller::alloc(main_thread), init] }
    }
}
