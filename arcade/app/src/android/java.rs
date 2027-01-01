//! The part of Android that only speaks Java: just what the app has to say to
//! it. Every type here is Android's own or Java's, with its name there on the
//! right. A method is called what it is called there, as Rust writes names:
//! `get_window` is `getWindow`.
use jni::bind_java_type;

bind_java_type! {
    pub Activity => android.app.Activity,
    type_map {
        ContentResolver => android.content.ContentResolver,
        Intent => android.content.Intent,
        Window => android.view.Window,
        WindowManager => android.view.WindowManager,
    },
    methods {
        fn get_content_resolver() -> ContentResolver,
        fn get_system_service(name: JString) -> JObject,
        fn get_window() -> Window,
        fn get_window_manager() -> WindowManager,
        fn move_task_to_back(non_root: jboolean) -> jboolean,
        fn start_activity(intent: Intent),
    },
}

// The window.

bind_java_type! {
    pub Window => android.view.Window,
    type_map {
        View => android.view.View,
        WindowInsetsController => android.view.WindowInsetsController,
    },
    methods {
        fn get_decor_view() -> View,
        non_null fn get_insets_controller() -> WindowInsetsController,
    },
}

bind_java_type! {
    pub WindowInsetsController => android.view.WindowInsetsController,
    methods {
        fn hide(types: jint),
        fn set_system_bars_behavior(behavior: jint),
    },
}

bind_java_type! {
    pub View => android.view.View,
    methods {
        fn announce_for_accessibility(text: JCharSequence),
        fn get_height() -> jint,
        fn get_width() -> jint,
        fn set_system_gesture_exclusion_rects(rects: JList),
    },
}

bind_java_type! {
    pub Collections => java.util.Collections,
    methods {
        static fn singleton_list(only: JObject) -> JList,
    },
}

bind_java_type! {
    pub WindowManager => android.view.WindowManager,
    type_map { WindowMetrics => android.view.WindowMetrics },
    methods {
        fn get_current_window_metrics() -> WindowMetrics,
    },
}

bind_java_type! {
    pub WindowMetrics => android.view.WindowMetrics,
    type_map {
        Rect => android.graphics.Rect,
        WindowInsets => android.view.WindowInsets,
    },
    methods {
        fn get_bounds() -> Rect,
        fn get_window_insets() -> WindowInsets,
    },
}

bind_java_type! {
    pub WindowInsets => android.view.WindowInsets,
    type_map { Insets => android.graphics.Insets },
    methods {
        fn get_insets(types: jint) -> Insets,
    },
}

bind_java_type! {
    pub WindowInsetsType => android.view.WindowInsets::Type,
    methods {
        static fn display_cutout() -> jint,
        static fn system_bars() -> jint,
    },
}

bind_java_type! {
    pub Insets => android.graphics.Insets,
    fields {
        bottom: jint,
        left: jint,
        right: jint,
        top: jint,
    },
}

bind_java_type! {
    pub Rect => android.graphics.Rect,
    constructors {
        fn new(left: jint, top: jint, right: jint, bottom: jint),
    },
    methods {
        fn height() -> jint,
        fn width() -> jint,
    },
}

// What the player feels and hears, and how they have set up their phone.

bind_java_type! {
    pub Vibrator => android.os.Vibrator,
    type_map { VibrationEffect => android.os.VibrationEffect },
    methods {
        fn vibrate(effect: VibrationEffect),
    },
}

bind_java_type! {
    pub VibrationEffect => android.os.VibrationEffect,
    methods {
        static fn create_one_shot(
            milliseconds: jlong,
            amplitude: jint,
        ) -> VibrationEffect,
        static fn create_predefined(effect: jint) -> VibrationEffect,
    },
}

bind_java_type! {
    pub AudioManager => android.media.AudioManager,
    methods {
        fn is_music_active() -> jboolean,
    },
}

bind_java_type! {
    pub GlobalSettings => android.provider.Settings::Global,
    type_map { ContentResolver => android.content.ContentResolver },
    methods {
        static fn get_float(
            resolver: ContentResolver,
            name: JString,
            otherwise: jfloat,
        ) -> jfloat,
    },
}

// A file among the player's own, and a sheet that offers to send it.

bind_java_type! {
    pub ContentResolver => android.content.ContentResolver,
    type_map {
        ContentValues => android.content.ContentValues,
        ParcelFileDescriptor => android.os.ParcelFileDescriptor,
        Uri => android.net.Uri,
    },
    methods {
        non_null fn insert(into: Uri, values: ContentValues) -> Uri,
        non_null fn open_file_descriptor(
            uri: Uri,
            mode: JString,
        ) -> ParcelFileDescriptor,
    },
}

bind_java_type! {
    pub ContentValues => android.content.ContentValues,
    constructors {
        fn new(),
    },
    methods {
        fn put(key: JString, value: JString),
    },
}

bind_java_type! {
    pub Images => android.provider.MediaStore::Images::Media,
    type_map { Uri => android.net.Uri },
    fields {
        static external_content_uri {
            sig = Uri,
            name = "EXTERNAL_CONTENT_URI",
        },
    },
}

bind_java_type! {
    pub Downloads => android.provider.MediaStore::Downloads,
    type_map { Uri => android.net.Uri },
    fields {
        static external_content_uri {
            sig = Uri,
            name = "EXTERNAL_CONTENT_URI",
        },
    },
}

bind_java_type! {
    pub Uri => android.net.Uri,
    type_map { Parcelable => android.os.Parcelable },
    is_instance_of { Parcelable },
}

bind_java_type! { pub Parcelable => android.os.Parcelable }

bind_java_type! {
    pub ParcelFileDescriptor => android.os.ParcelFileDescriptor,
    methods {
        fn detach_fd() -> jint,
    },
}

bind_java_type! {
    pub Intent => android.content.Intent,
    type_map { Parcelable => android.os.Parcelable },
    constructors {
        fn new(action: JString),
    },
    methods {
        fn add_flags(flags: jint) -> Intent,
        static fn create_chooser(
            target: Intent,
            title: JCharSequence,
        ) -> Intent,
        fn put_extra(name: JString, value: Parcelable) -> Intent,
        fn set_type(kind: JString) -> Intent,
    },
}
