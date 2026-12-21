fn main() {
    #[cfg(not(target_os = "android"))]
    shin_motion::run(Default::default());
}
