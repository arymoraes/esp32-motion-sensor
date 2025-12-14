use std::fmt;

#[derive(Debug)]
pub enum AppError {
    Led,
    MotionSensor,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Led => write!(f, "LED strip error"),
            AppError::MotionSensor => write!(f, "Motion sensor error"),
        }
    }
}

impl std::error::Error for AppError {}
