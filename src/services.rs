use std::collections::HashSet;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use rand::Rng;

use crate::domain::*;
use crate::error::ServiceError;

pub trait FlightService: Send + Sync {
    fn reserve(&self, request: &BookingRequest) -> Result<FlightConfirmation, ServiceError>;
    fn cancel(&self, confirmation: &FlightConfirmation) -> Result<(), ServiceError>;
}

pub struct FlightServiceImpl {
    failure_rate: f64,
    cancelled: Mutex<HashSet<String>>,
}

impl FlightServiceImpl {
    pub fn new(failure_rate: f64) -> Self {
        FlightServiceImpl {
            failure_rate,
            cancelled: Mutex::new(HashSet::new()),
        }
    }
}

impl FlightService for FlightServiceImpl {
    fn reserve(&self, request: &BookingRequest) -> Result<FlightConfirmation, ServiceError> {
        thread::sleep(Duration::from_millis(500));
        let mut rng = rand::thread_rng();

        if rng.gen_bool(self.failure_rate) {
            return Err(ServiceError::FlightNotAvailable(format!(
                "Flight {} has no available seats",
                request.flight.flight_id
            )));
        }

        let code = format!("FL{:06X}", rng.gen_range(0u32..0x1000000));
        Ok(FlightConfirmation {
            booking_id: request.booking_id.clone(),
            flight_id: request.flight.flight_id.clone(),
            confirmation_code: code,
            status: "RESERVED".to_string(),
        })
    }

    fn cancel(&self, confirmation: &FlightConfirmation) -> Result<(), ServiceError> {
        thread::sleep(Duration::from_millis(200));
        let mut cancelled = self.cancelled.lock().unwrap();
        if !cancelled.insert(confirmation.confirmation_code.clone()) {
            println!(
                "  [FlightService] Already cancelled, skipping: {}",
                confirmation
            );
            return Ok(());
        }
        println!("  [FlightService] Cancelled: {}", confirmation);
        Ok(())
    }
}

pub trait PaymentService: Send + Sync {
    fn charge(&self, request: &BookingRequest) -> Result<PaymentReceipt, ServiceError>;
    fn refund(&self, receipt: &PaymentReceipt) -> Result<(), ServiceError>;
}

pub struct PaymentServiceImpl {
    failure_rate: f64,
    refunded: Mutex<HashSet<String>>,
}

impl PaymentServiceImpl {
    pub fn new(failure_rate: f64) -> Self {
        PaymentServiceImpl {
            failure_rate,
            refunded: Mutex::new(HashSet::new()),
        }
    }
}

impl PaymentService for PaymentServiceImpl {
    fn charge(&self, request: &BookingRequest) -> Result<PaymentReceipt, ServiceError> {
        thread::sleep(Duration::from_millis(800));
        let mut rng = rand::thread_rng();

        if rng.gen_bool(self.failure_rate) {
            return Err(ServiceError::PaymentDeclined(format!(
                "Payment of ${:.2} declined for card holder {}",
                request.payment.amount, request.payment.card_holder
            )));
        }

        let txn = format!("TXN{:010X}", rng.gen_range(0u64..0x100000000));
        Ok(PaymentReceipt {
            booking_id: request.booking_id.clone(),
            transaction_id: txn,
            amount: request.payment.amount,
            status: "PAID".to_string(),
        })
    }

    fn refund(&self, receipt: &PaymentReceipt) -> Result<(), ServiceError> {
        thread::sleep(Duration::from_millis(600));
        let mut refunded = self.refunded.lock().unwrap();
        if !refunded.insert(receipt.transaction_id.clone()) {
            println!(
                "  [PaymentService] Already refunded, skipping: {}",
                receipt
            );
            return Ok(());
        }
        println!("  [PaymentService] Refunded: {}", receipt);
        Ok(())
    }
}

pub trait NotificationService: Send + Sync {
    fn send_confirmation(
        &self,
        request: &BookingRequest,
        confirmation: &FlightConfirmation,
    ) -> Result<(), ServiceError>;
}

pub struct NotificationServiceImpl {
    failure_rate: f64,
}

impl NotificationServiceImpl {
    pub fn new(failure_rate: f64) -> Self {
        NotificationServiceImpl { failure_rate }
    }
}

impl NotificationService for NotificationServiceImpl {
    fn send_confirmation(
        &self,
        request: &BookingRequest,
        confirmation: &FlightConfirmation,
    ) -> Result<(), ServiceError> {
        thread::sleep(Duration::from_millis(300));
        let mut rng = rand::thread_rng();

        if rng.gen_bool(self.failure_rate) {
            return Err(ServiceError::NotificationFailed(format!(
                "Failed to send email to {}",
                request.passenger.email
            )));
        }

        println!(
            "  [NotificationService] Email sent to {} for booking {}",
            request.passenger.email, confirmation.confirmation_code
        );
        Ok(())
    }
}
