use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

/// Initialize the telemetry system (logging)
pub fn init_telemetry(log_level: &str, log_file: Option<&std::path::Path>, json_format: bool) {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(log_level));

    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(true)
        .with_thread_ids(false)
        .with_file(true)
        .with_line_number(true);

    let fmt_layer = if json_format {
        fmt_layer.json().boxed()
    } else {
        fmt_layer.boxed()
    };

    let registry = tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer);

    // Add file appender if specified
    if let Some(path) = log_file {
        let file_appender = tracing_appender::rolling::daily(
            path.parent().unwrap_or(std::path::Path::new(".")),
            path.file_name().and_then(|n| n.to_str()).unwrap_or("freecode.log"),
        );

        let file_layer = tracing_subscriber::fmt::layer()
            .with_writer(file_appender)
            .with_ansi(false)
            .with_target(true);

        registry.with(file_layer).init();
    } else {
        registry.init();
    }
}

/// Crash recovery and error reporting
pub mod crash_recovery {
    use std::panic;
    use tracing::error;

    /// Install a panic hook that logs crashes
    pub fn install_panic_hook() {
        let default_hook = panic::take_hook();
        
        panic::set_hook(Box::new(move |info| {
            let panic_msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic".to_string()
            };

            let location = info.location()
                .map(|l| format!("{}:{}", l.file(), l.line()))
                .unwrap_or_else(|| "unknown location".to_string());

            error!(
                event = "panic",
                message = %panic_msg,
                location = %location,
                "Application panicked"
            );

            // Write crash report to file
            let crash_report = format!(
                "FreeCode Crash Report\n=====================\nTime: {}\nLocation: {}\nMessage: {}\n",
                chrono::Utc::now().to_rfc3339(),
                location,
                panic_msg
            );

            if let Some(data_dir) = freecode_core::config::FreeCodeConfig::data_dir() {
                let crash_path = data_dir.join("crashes");
                let _ = std::fs::create_dir_all(&crash_path);
                let crash_file = crash_path.join(format!(
                    "crash-{}.log",
                    chrono::Utc::now().format("%Y%m%d-%H%M%S")
                ));
                let _ = std::fs::write(&crash_file, &crash_report);
            }

            // Call the default hook for backtrace
            default_hook(info);
        }));
    }

    /// Check for previous crashes and report them
    pub fn check_previous_crashes() -> Vec<std::path::PathBuf> {
        let mut crashes = Vec::new();
        
        if let Some(data_dir) = freecode_core::config::FreeCodeConfig::data_dir() {
            let crash_dir = data_dir.join("crashes");
            if crash_dir.exists() {
                if let Ok(entries) = std::fs::read_dir(&crash_dir) {
                    for entry in entries.filter_map(|e| e.ok()) {
                        crashes.push(entry.path());
                    }
                }
            }
        }
        
        crashes
    }
}
