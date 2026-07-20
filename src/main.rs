use std::sync::Arc;
use std::thread;

mod domain;
mod error;
mod orchestrator;
mod services;

use domain::*;
use orchestrator::*;
use services::*;

fn main() {
    println!("====================================================");
    println!("  Distributed Flight Booking System (Saga Pattern)");
    println!("====================================================\n");

    let flight_service = FlightServiceImpl::new(0.3);
    let payment_service = PaymentServiceImpl::new(0.3);
    let notification_service = NotificationServiceImpl::new(0.2);

    let orchestrator = Arc::new(SagaOrchestrator::new(
        Box::new(flight_service),
        Box::new(payment_service),
        Box::new(notification_service),
    ));

    let bookings = vec![
        ("BK001", "Nervo", "nolalla@email.com", "AB123456", "AR1234"),
        ("BK002", "Valeria", "vchavez@email.com", "CD789012", "AR5678"),
    ];

    let mut handles = Vec::new();

    for (id, name, email, passport, flight_id) in bookings {
        let orchestrator = Arc::clone(&orchestrator);
        let request = BookingRequest {
            booking_id: id.to_string(),
            passenger: PassengerInfo {
                name: name.to_string(),
                email: email.to_string(),
                passport: passport.to_string(),
            },
            flight: FlightInfo {
                flight_id: flight_id.to_string(),
                airline: "Aerolineas Argentinas".to_string(),
                origin: "EZE".to_string(),
                destination: "MAD".to_string(),
                departure: "2026-08-15 23:55".to_string(),
                arrival: "2026-08-16 17:30".to_string(),
            },
            payment: PaymentInfo {
                card_holder: name.to_string(),
                amount: 850.50,
                currency: "USD".to_string(),
            },
        };

        handles.push(thread::spawn(move || {
            println!("\n--- Booking {}: {} to {} ---", id, name, flight_id);
            match orchestrator.book_flight(request) {
                Ok(history) => {
                    println!("  RESULT: SUCCESS for {}", history.request.passenger.name);
                }
                Err(e) => {
                    println!("  RESULT: FAILED for {} — {}", name, e);
                }
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("\n====================================================");
    println!("  All bookings processed.");
    println!("====================================================");
}
