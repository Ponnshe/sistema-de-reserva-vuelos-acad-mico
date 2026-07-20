use crate::domain::*;
use crate::error::*;
use crate::services::*;

pub struct SagaOrchestrator {
    flight: Box<dyn FlightService>,
    payment: Box<dyn PaymentService>,
    notification: Box<dyn NotificationService>,
}

impl SagaOrchestrator {
    pub fn new(
        flight: Box<dyn FlightService>,
        payment: Box<dyn PaymentService>,
        notification: Box<dyn NotificationService>,
    ) -> Self {
        SagaOrchestrator {
            flight,
            payment,
            notification,
        }
    }

    pub fn book_flight(&self, request: BookingRequest) -> Result<BookingHistory, SagaError> {
        let mut history = BookingHistory::new(request.clone());
        let mut completed_steps: Vec<SagaStep> = Vec::new();

        // Step 1: Reserve the flight
        let flight_confirmation = match self.flight.reserve(&request) {
            Ok(c) => {
                println!("  ✓ Step 1/3: Flight reserved → {}", c);
                completed_steps.push(SagaStep::ReserveFlight);
                c
            }
            Err(e) => {
                return Err(SagaError::new(SagaStep::ReserveFlight, e, vec![]));
            }
        };
        history.flight_confirmation = Some(flight_confirmation.clone());

        // Step 2: Process payment
        let payment_receipt = match self.payment.charge(&request) {
            Ok(p) => {
                println!("  ✓ Step 2/3: Payment processed → {}", p);
                completed_steps.push(SagaStep::ProcessPayment);
                p
            }
            Err(e) => {
                let comp_errors = self.compensate(&history, &completed_steps);
                return Err(SagaError::new(SagaStep::ProcessPayment, e, comp_errors));
            }
        };
        history.payment_receipt = Some(payment_receipt.clone());

        // Step 3: Send notification
        match self.notification.send_confirmation(&request, &flight_confirmation) {
            Ok(()) => {
                println!(
                    "  ✓ Step 3/3: Notification sent to {}",
                    request.passenger.email
                );
                completed_steps.push(SagaStep::SendNotification);
            }
            Err(e) => {
                let comp_errors = self.compensate(&history, &completed_steps);
                return Err(SagaError::new(SagaStep::SendNotification, e, comp_errors));
            }
        }

        println!(
            "  ✅ Booking completed successfully for {}!",
            request.passenger.name
        );
        Ok(history)
    }

    fn compensate(
        &self,
        history: &BookingHistory,
        completed_steps: &[SagaStep],
    ) -> Vec<CompensationError> {
        let mut errors = Vec::new();
        println!(
            "  ⚠ Starting compensation for {} completed step(s)...",
            completed_steps.len()
        );

        for step in completed_steps.iter().rev() {
            let result = match step {
                SagaStep::ReserveFlight => {
                    if let Some(ref conf) = history.flight_confirmation {
                        println!("  ↺ Compensating: cancelling flight reservation...");
                        self.flight.cancel(conf)
                    } else {
                        Ok(())
                    }
                }
                SagaStep::ProcessPayment => {
                    if let Some(ref receipt) = history.payment_receipt {
                        println!("  ↺ Compensating: refunding payment...");
                        self.payment.refund(receipt)
                    } else {
                        Ok(())
                    }
                }
                SagaStep::SendNotification => Ok(()),
            };

            if let Err(e) = result {
                errors.push(CompensationError {
                    step: step.clone(),
                    error: e,
                });
            }
        }

        if errors.is_empty() {
            println!("  ✓ Compensation completed successfully");
        } else {
            println!(
                "  ✗ Compensation completed with {} error(s)",
                errors.len()
            );
        }

        errors
    }
}
