//! The date where the player is: every day has a tower of its own.

/// Today, as `2026-12-27`.
pub fn today() -> String {
    // SAFETY: `time` takes a null pointer for "only tell me", and `localtime_r`
    // writes the date into `date`, which is ours and has room for it. A date of
    // all zeros is a valid one to start from.
    #[allow(unsafe_code)]
    let date = unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut date: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut date);
        date
    };
    // C counts the years from 1900, and the months from 0.
    format!(
        "{:04}-{:02}-{:02}",
        date.tm_year + 1900,
        date.tm_mon + 1,
        date.tm_mday
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_is_the_date_the_system_tells() {
        let said = std::process::Command::new("date")
            .arg("+%Y-%m-%d")
            .output()
            .unwrap();
        assert_eq!(
            super::today(),
            String::from_utf8(said.stdout).unwrap().trim()
        );
    }
}
