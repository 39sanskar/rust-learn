use std::fs;
use std::io;
use std::fmt;
use std::error::Error;

// =====================================================
// 1. DOMAIN + APPLICATION ERROR (single file)
// =====================================================
#[derive(Debug)]
pub enum AppError {
    // File system errors
    FileNotFound { path: String },
    PermissionDenied { path: String },

    // Business / validation errors
    InvalidConfig { reason: String },
    MissingField { field: &'static str },

    // Fallback system error
    Io(io::Error),
}

// =====================================================
// 2. USER-FRIENDLY ERROR MESSAGES
// =====================================================
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::FileNotFound { path } =>
                write!(f, "File not found: {}", path),

            AppError::PermissionDenied { path } =>
                write!(f, "Permission denied while accessing: {}", path),

            AppError::InvalidConfig { reason } =>
                write!(f, "Invalid configuration: {}", reason),

            AppError::MissingField { field } =>
                write!(f, "Missing required field: {}", field),

            AppError::Io(err) =>
                write!(f, "Unexpected I/O error: {}", err),
        }
    }
}

// =====================================================
// 3. ERROR CHAINING (observability)
// =====================================================
impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Io(err) => Some(err),
            _ => None,
        }
    }
}

// =====================================================
// 4. AUTOMATIC ERROR CONVERSION
// =====================================================
impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        AppError::Io(err)
    }
}

// =====================================================
// 5. CORE BUSINESS LOGIC
// =====================================================
fn load_config(path: &str) -> Result<String, AppError> {
    let content = fs::read_to_string(path).map_err(|err| {
        match err.kind() {
            io::ErrorKind::NotFound =>
                AppError::FileNotFound { path: path.into() },

            io::ErrorKind::PermissionDenied =>
                AppError::PermissionDenied { path: path.into() },

            _ => AppError::Io(err),
        }
    })?;

    // Business validations
    if content.trim().is_empty() {
        return Err(AppError::InvalidConfig {
            reason: "config file is empty".into(),
        });
    }

    if !content.contains("database_url") {
        return Err(AppError::MissingField {
            field: "database_url",
        });
    }

    Ok(content)
}

// =====================================================
// 6. APPLICATION ENTRY (clean & composable)
// =====================================================
fn start_app() -> Result<(), AppError> {
    let config = load_config("config.toml")?;
    println!("Config loaded successfully:\n{}", config);
    Ok(())
}

// =====================================================
// 7. TOP-LEVEL ERROR HANDLING
// =====================================================
pub fn show_error() {
    if let Err(err) = start_app() {
        eprintln!("Application failed: {}", err);

        // Print full error chain (logs / debugging)
        let mut source = err.source();
        while let Some(e) = source {
            eprintln!("Caused by: {}", e);
            source = e.source();
        }
    }

    println!("Application exited safely");
}
