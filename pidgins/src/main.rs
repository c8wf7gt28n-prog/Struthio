#![cfg_attr(target_os = "ios", no_main)]
#[cfg(target_os = "ios")]
extern crate pidgins;

#[cfg(not(target_os = "ios"))]
fn main() {
    pidgins::main()
}
