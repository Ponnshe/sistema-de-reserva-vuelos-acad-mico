# Flight Booking System — Saga Pattern

Sistema de reserva de vuelos que implementa el patrón **Saga orquestado** para manejo de transacciones distribuidas, evitando los problemas de bloqueo y escalabilidad del Two-Phase Commit.

## Arquitectura

- **Saga Orchestrator** — coordina los 3 pasos (ReserveFlight → ProcessPayment → SendNotification) y ejecuta compensaciones LIFO ante fallos.
- **Flight Service** — reserva y cancela asientos.
- **Payment Service** — cobra y reembolsa pagos.
- **Notification Service** — envía confirmaciones por email (sin compensación).

## Ejecución

```bash
cargo run --release
```

Lanza 2 reservas concurrentes con fallos aleatorios configurables mediante `failure_rate`.

## Dependencias

- `rand = "0.8"`
