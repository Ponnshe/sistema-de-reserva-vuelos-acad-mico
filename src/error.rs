use std::fmt;

use crate::domain::SagaStep;

#[derive(Debug, Clone)]
pub enum ServiceError {
    FlightNotAvailable(String),
    PaymentDeclined(String),
    PaymentTimeout(String),
    NotificationFailed(String),
    Internal(String),
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::FlightNotAvailable(msg) => write!(f, "Flight not available: {}", msg),
            ServiceError::PaymentDeclined(msg) => write!(f, "Payment declined: {}", msg),
            ServiceError::PaymentTimeout(msg) => write!(f, "Payment timeout: {}", msg),
            ServiceError::NotificationFailed(msg) => write!(f, "Notification failed: {}", msg),
            ServiceError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompensationError {
    pub step: SagaStep,
    pub error: ServiceError,
}

impl fmt::Display for CompensationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Compensation failed for step '{}': {}", self.step, self.error)
    }
}

#[derive(Debug, Clone)]
pub struct SagaError {
    pub failed_step: SagaStep,
    pub error: ServiceError,
    pub compensation_errors: Vec<CompensationError>,
}

impl SagaError {
    pub fn new(
        failed_step: SagaStep,
        error: ServiceError,
        compensation_errors: Vec<CompensationError>,
    ) -> Self {
        SagaError {
            failed_step,
            error,
            compensation_errors,
        }
    }
}

impl fmt::Display for SagaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Saga failed at step '{}': {}", self.failed_step, self.error)?;
        if !self.compensation_errors.is_empty() {
            write!(f, " (with {} compensation error(s))", self.compensation_errors.len())?;
        }
        Ok(())
    }
}
