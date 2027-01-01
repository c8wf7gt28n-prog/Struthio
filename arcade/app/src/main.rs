//! The program that an iPhone starts. Android starts a library instead:
//! `android_main`, in `android`.
fn main() {
    #[cfg(target_os = "ios")]
    struthio_app::iphone::run();

    #[cfg(not(target_os = "ios"))]
    eprintln!(
        "STRUTHIO is an app for a phone. \
         On a computer it is played in a browser."
    );
}
