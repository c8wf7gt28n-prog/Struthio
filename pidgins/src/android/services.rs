//! OS features that Android only exposes through the platform's managed APIs.
//! All JNI references remain on NativeActivity's UI thread, inside one local
//! frame per operation. There are no application classes or DEX files.
use super::ndk::{
    jclass, jfieldID, jmethodID, jobject, jvalue, ANativeActivity, JNIEnv, JNINativeInterface,
};
use std::{ffi::CStr, ptr};

type Obj = jobject;
type Name = &'static CStr;
type Result<T> = std::result::Result<T, ()>;

// Private to this module. Call sites use the matching Android method signatures
// and argument arrays. The pointers must not escape the scoped UI operation.
struct Ui<'a> {
    env: *mut JNIEnv,
    api: &'a JNINativeInterface,
    activity: Obj,
    sdk: i32,
}

fn int(i: i32) -> jvalue {
    jvalue { i }
}
fn object(l: Obj) -> jvalue {
    jvalue { l }
}

/// Must run on the activity thread, with a live NativeActivity.
unsafe fn scoped<T>(a: *mut ANativeActivity, f: impl FnOnce(&Ui<'_>) -> Result<T>) -> Result<T> {
    let env = (*a).env;
    let api = &**env;
    let ui = Ui {
        env,
        api,
        activity: (*a).clazz,
        sdk: (*a).sdkVersion,
    };
    if (api.PushLocalFrame.unwrap())(env, 48) != 0 {
        (api.ExceptionClear.unwrap())(env);
        return Err(());
    }
    let result = f(&ui);
    (api.PopLocalFrame.unwrap())(env, ptr::null_mut());
    result
}

impl Ui<'_> {
    // Do not make another JNI call with a pending exception (e.g. a device
    // without a handler for a sharing intent). A failed service is optional.
    fn check(&self) -> Result<()> {
        unsafe {
            if (self.api.ExceptionCheck.unwrap())(self.env) != 0 {
                (self.api.ExceptionClear.unwrap())(self.env);
                return Err(());
            }
        }
        Ok(())
    }

    fn required<T>(&self, value: *mut T) -> Result<*mut T> {
        self.check()?;
        if value.is_null() {
            Err(())
        } else {
            Ok(value)
        }
    }

    fn text(&self, value: &str) -> Result<Obj> {
        let units: Vec<_> = value.encode_utf16().collect();
        self.required(unsafe {
            (self.api.NewString.unwrap())(self.env, units.as_ptr(), units.len() as i32)
        })
    }

    fn class(&self, name: Name) -> Result<jclass> {
        self.required(unsafe { (self.api.FindClass.unwrap())(self.env, name.as_ptr()) })
    }

    fn kind(&self, receiver: Obj) -> Result<jclass> {
        self.required(unsafe { (self.api.GetObjectClass.unwrap())(self.env, receiver) })
    }

    fn method(&self, receiver: Obj, name: Name, sig: Name) -> Result<jmethodID> {
        let class = self.kind(receiver)?;
        self.required(unsafe {
            (self.api.GetMethodID.unwrap())(self.env, class, name.as_ptr(), sig.as_ptr())
        })
    }

    fn int_field(&self, receiver: Obj, name: Name) -> Result<jfieldID> {
        let class = self.kind(receiver)?;
        self.required(unsafe {
            (self.api.GetFieldID.unwrap())(self.env, class, name.as_ptr(), c"I".as_ptr())
        })
    }

    fn value(&self, receiver: Obj, name: Name) -> Result<i32> {
        let field = self.int_field(receiver, name)?;
        let value = unsafe { (self.api.GetIntField.unwrap())(self.env, receiver, field) };
        self.check()?;
        Ok(value)
    }

    fn void(&self, receiver: Obj, name: Name, sig: Name, args: &[jvalue]) -> Result<()> {
        let id = self.method(receiver, name, sig)?;
        unsafe { (self.api.CallVoidMethodA.unwrap())(self.env, receiver, id, args.as_ptr()) }
        self.check()
    }

    fn call(&self, receiver: Obj, name: Name, sig: Name, args: &[jvalue]) -> Result<Obj> {
        let id = self.method(receiver, name, sig)?;
        self.required(unsafe {
            (self.api.CallObjectMethodA.unwrap())(self.env, receiver, id, args.as_ptr())
        })
    }

    fn static_call(&self, class: jclass, name: Name, sig: Name, args: &[jvalue]) -> Result<Obj> {
        let id = self.required(unsafe {
            (self.api.GetStaticMethodID.unwrap())(self.env, class, name.as_ptr(), sig.as_ptr())
        })?;
        self.required(unsafe {
            (self.api.CallStaticObjectMethodA.unwrap())(self.env, class, id, args.as_ptr())
        })
    }

    fn number(&self, receiver: Obj, name: Name) -> Result<i32> {
        let id = self.method(receiver, name, c"()I")?;
        let n = unsafe { (self.api.CallIntMethodA.unwrap())(self.env, receiver, id, ptr::null()) };
        self.check()?;
        Ok(n)
    }

    fn window(&self) -> Result<Obj> {
        self.call(self.activity, c"getWindow", c"()Landroid/view/Window;", &[])
    }

    fn decor(&self) -> Result<Obj> {
        self.call(
            self.window()?,
            c"getDecorView",
            c"()Landroid/view/View;",
            &[],
        )
    }
}

pub(super) unsafe fn configure(a: *mut ANativeActivity) {
    let _ = scoped(a, |ui| {
        // AudioManager.STREAM_MUSIC
        ui.void(ui.activity, c"setVolumeControlStream", c"(I)V", &[int(3)])?;
        let window = ui.window()?;
        if ui.sdk >= 30 {
            ui.void(
                window,
                c"setDecorFitsSystemWindows",
                c"(Z)V",
                &[jvalue { z: 0 }],
            )?;
        }
        let attrs = ui.call(
            window,
            c"getAttributes",
            c"()Landroid/view/WindowManager$LayoutParams;",
            &[],
        )?;
        let mode = ui.int_field(attrs, c"layoutInDisplayCutoutMode")?;
        // LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES, available since API 28.
        (ui.api.SetIntField.unwrap())(ui.env, attrs, mode, 1);
        ui.check()?;
        ui.void(
            window,
            c"setAttributes",
            c"(Landroid/view/WindowManager$LayoutParams;)V",
            &[object(attrs)],
        )
    });
}

pub(super) unsafe fn immersive(a: *mut ANativeActivity) {
    let _ = scoped(a, |ui| {
        if ui.sdk >= 30 {
            let bars = ui.call(
                ui.window()?,
                c"getInsetsController",
                c"()Landroid/view/WindowInsetsController;",
                &[],
            )?;
            // BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE, then status, navigation and caption.
            ui.void(bars, c"setSystemBarsBehavior", c"(I)V", &[int(2)])?;
            ui.void(bars, c"hide", c"(I)V", &[int(1 | 2 | 4)])
        } else {
            // IMMERSIVE_STICKY | FULLSCREEN | HIDE_NAVIGATION.
            ui.void(
                ui.decor()?,
                c"setSystemUiVisibility",
                c"(I)V",
                &[int(4096 | 4 | 2)],
            )
        }
    });
}

pub(super) unsafe fn safe_area(a: *mut ANativeActivity) -> Option<(i32, i32)> {
    scoped(a, |ui| {
        let insets = ui.call(
            ui.decor()?,
            c"getRootWindowInsets",
            c"()Landroid/view/WindowInsets;",
            &[],
        )?;
        let (mut top, mut bottom) = (0, 0);
        if let Ok(cut) = ui.call(
            insets,
            c"getDisplayCutout",
            c"()Landroid/view/DisplayCutout;",
            &[],
        ) {
            top = ui.number(cut, c"getSafeInsetTop")?;
            bottom = ui.number(cut, c"getSafeInsetBottom")?;
        }
        if ui.sdk >= 29 {
            let gestures = ui.call(
                insets,
                c"getMandatorySystemGestureInsets",
                c"()Landroid/graphics/Insets;",
                &[],
            )?;
            top = top.max(ui.value(gestures, c"top")?);
            bottom = bottom.max(ui.value(gestures, c"bottom")?);
        }
        Ok((top, bottom))
    })
    .ok()
}

pub(super) unsafe fn feedback(a: *mut ANativeActivity, strong: bool) {
    let _ = scoped(a, |ui| {
        let decor = ui.decor()?;
        let id = ui.method(decor, c"performHapticFeedback", c"(I)Z")?;
        // LONG_PRESS or CLOCK_TICK. This respects the system haptic switch.
        let strength = int(if strong { 0 } else { 4 });
        (ui.api.CallBooleanMethodA.unwrap())(ui.env, decor, id, &strength);
        ui.check()
    });
}

pub(super) unsafe fn share(a: *mut ANativeActivity, score: i64) {
    let sent = scoped(a, |ui| {
        let class = ui.class(c"android/content/Intent")?;
        let constructor = ui.required((ui.api.GetMethodID.unwrap())(
            ui.env,
            class,
            c"<init>".as_ptr(),
            c"(Ljava/lang/String;)V".as_ptr(),
        ))?;
        let action = object(ui.text("android.intent.action.SEND")?);
        let send = ui.required((ui.api.NewObjectA.unwrap())(
            ui.env,
            class,
            constructor,
            &action,
        ))?;
        ui.call(
            send,
            c"setType",
            c"(Ljava/lang/String;)Landroid/content/Intent;",
            &[object(ui.text("text/plain")?)],
        )?;
        let message = format!("PIDGINS • My best score is {score}. Can you beat it?");
        ui.call(
            send,
            c"putExtra",
            c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
            &[
                object(ui.text("android.intent.extra.TEXT")?),
                object(ui.text(&message)?),
            ],
        )?;
        let chooser = ui.static_call(
            class,
            c"createChooser",
            c"(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
            &[object(send), object(ui.text("Share your score")?)],
        )?;
        ui.void(
            ui.activity,
            c"startActivity",
            c"(Landroid/content/Intent;)V",
            &[object(chooser)],
        )
    });
    if sent.is_err() {
        let _ = scoped(a, |ui| {
            let toast = ui.static_call(
                ui.class(c"android/widget/Toast")?,
                c"makeText",
                c"(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;",
                &[
                    object(ui.activity),
                    object(ui.text("No sharing app available")?),
                    int(0),
                ],
            )?;
            ui.void(toast, c"show", c"()V", &[])
        });
    }
}
