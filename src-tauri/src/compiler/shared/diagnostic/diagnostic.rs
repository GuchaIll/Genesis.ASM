#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssemblyDiagnostic {
    pub message: String, // the error message to be displayed to the user
    pub line: usize,     // the line number in the source code where the error occurred
    pub column: usize,   // the column number in the source code where the error occurred
    pub severity: DiagnosticSeverity, // the severity of the diagnostic (error, warning, info
}

impl AssemblyDiagnostic {

    pub fn new(
        message: String,
        line: usize,
        column: usize,
        severity: DiagnosticSeverity,
    ) -> AssemblyDiagnostic {
        AssemblyDiagnostic {
            message,
            line,
            column,
            severity,
        }
    }

    pub fn is_error(&self) -> bool {
        self.severity == DiagnosticSeverity::Error
    }

    pub fn error(message: String, line: usize, column: usize) -> AssemblyDiagnostic {
        AssemblyDiagnostic::new(message, line, column, DiagnosticSeverity::Error)
    }
}