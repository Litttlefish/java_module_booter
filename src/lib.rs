use std::ffi::{CStr, c_char, c_void};
use std::process::Command;
use std::time::Duration;
use time::{OffsetDateTime, macros::format_description};

fn log(msg: &str) {
    println!(
        "[{}] {}",
        OffsetDateTime::now_local()
            .unwrap_or_else(|_| OffsetDateTime::now_utc())
            .format(&format_description!(
                version = 3,
                "[hour]:[minute]:[second].[subsecond digits:3]"
            ))
            .unwrap(),
        msg
    );
}

fn load(mut module: String) {
    module.push('\0');
    let h =
        unsafe { windows_sys::Win32::System::LibraryLoader::LoadLibraryA(module.as_ptr().cast()) };
    module.pop();
    if h.is_null() {
        log(&format!(
            "LoadLibrary failed for {module}: {}",
            std::io::Error::last_os_error()
        ));
    } else {
        log(&format!("Module {module} loaded, handle: {h:p}"));
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Agent_OnLoad(
    _vm: *mut c_void,
    options: *mut c_char,
    _reserved: *mut c_void,
) -> i32 {
    log("Loading module(s)");

    let args = if options.is_null() {
        std::borrow::Cow::from(String::new())
    } else {
        unsafe { CStr::from_ptr(options) }.to_string_lossy()
    };

    let mut module = Vec::new();

    for arg in args.split(';') {
        let mut kv = arg.splitn(2, '@');
        match (kv.next(), kv.next()) {
            (Some(""), _) => {
                continue;
            }
            (Some("SKIF"), _) => {
                log(&format!("Starting Special K Global Injector"));
                _ = Command::new("SKIF")
                    .args(&["Start", "Temp", "ServiceMode"])
                    .spawn()
                    .inspect_err(|e| log(&format!("Global Injector failed to start, reason: {e}")));
            }
            (Some("-SKIF"), _) => (),
            (Some(path), Some(delay)) if !delay.starts_with('-') => {
                module.push((
                    path.trim().trim_matches('"').trim().to_owned(),
                    delay.trim().parse::<u64>().unwrap_or_else(|e| {
                        log(&format!(
                            "Delay parse for {path} failed: {e}, will inject immediately"
                        ));
                        0
                    }),
                ));
            }
            (Some(path), None) => {
                let module = path.trim().trim_matches('"').trim().to_owned();
                log(&format!("Loading {module} in blocking way"));
                load(module);
            }
            _ => (),
        }
    }

    for (module, delay) in module.into_iter() {
        std::thread::spawn(move || {
            log(&format!("{module} will load after {delay}ms"));
            std::thread::sleep(Duration::from_millis(delay));
            load(module);
        });
    }
    0
}
