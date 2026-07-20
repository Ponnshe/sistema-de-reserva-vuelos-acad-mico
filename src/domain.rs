use std::fmt;

#[derive(Debug, Clone)]
pub struct PassengerInfo {
    pub name: String,
    pub email: String,
    pub passport: String,
}

#[derive(Debug, Clone)]
pub struct FlightInfo {
    pub flight_id: String,
    pub airline: String,
    pub origin: String,
    pub destination: String,
    pub departure: String,
    pub arrival: String,
}

#[derive(Debug, Clone)]
pub struct PaymentInfo {
    pub card_holder: String,
    pub amount: f64,
    pub currency: String,
}

#[derive(Debug, Clone)]
pub struct BookingRequest {
    pub booking_id: String,
    pub passenger: PassengerInfo,
    pub flight: FlightInfo,
    pub payment: PaymentInfo,
}

#[derive(Debug, Clone)]
pub struct FlightConfirmation {
    pub booking_id: String,
    pub flight_id: String,
    pub confirmation_code: String,
    pub status: String,
}

impl fmt::Display for FlightConfirmation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} [{}]", self.confirmation_code, self.status)
    }
}

#[derive(Debug, Clone)]
pub struct PaymentReceipt {
    pub booking_id: String,
    pub transaction_id: String,
    pub amount: f64,
    pub status: String,
}

impl fmt::Display for PaymentReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} [{}] (${:.2})", self.transaction_id, self.status, self.amount)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SagaStep {
    ReserveFlight,
    ProcessPayment,
    SendNotification,
}

impl fmt::Display for SagaStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SagaStep::ReserveFlight => write!(f, "ReserveFlight"),
            SagaStep::ProcessPayment => write!(f, "ProcessPayment"),
            SagaStep::SendNotification => write!(f, "SendNotification"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BookingHistory {
    pub request: BookingRequest,
    pub flight_confirmation: Option<FlightConfirmation>,
    pub payment_receipt: Option<PaymentReceipt>,
}

impl BookingHistory {
    pub fn new(request: BookingRequest) -> Self {
        BookingHistory {
            request,
            flight_confirmation: None,
            payment_receipt: None,
        }
    }
}
