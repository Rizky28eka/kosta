<div align="right">

**English** · [Bahasa Indonesia](README.id.md)

</div>

# Kosta: tidy boarding-house and rental management for owners and residents

[![Flutter](https://img.shields.io/badge/Flutter-02569B?style=flat-square&logo=flutter&logoColor=white)](#tech-stack)
[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)](#tech-stack)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-4169E1?style=flat-square&logo=postgresql&logoColor=white)](#tech-stack)
[![WhatsApp](https://img.shields.io/badge/WhatsApp-25D366?style=flat-square&logo=whatsapp&logoColor=white)](#tech-stack)

Kosta manages one boarding-house or rental business: room status, digital contracts, monthly bills with fines and deposits, electricity and water meters, repair tickets, announcements, prospective tenants with viewings, and occupancy. The manager enters rooms and rates. Prospects see the listing, schedule a viewing and sign a digital contract. Every month the system issues bills, reminds and computes fines. Residents pay, send meter photos and report repairs from their phones.

**Product form:** a Rust API, a Flutter app for residents (Android and iOS), a Flutter Web dashboard for the manager, and a public listing rendered on the server so search engines can read it.

## Table of contents

- [Background](#background)
- [Roles and permissions](#roles-and-permissions)
- [Features](#features)
- [Benefits](#benefits)
- [Design reference](#design-reference)
- [Architecture](#architecture)
- [Tech stack](#tech-stack)
- [Data model](#data-model)
- [Key flows](#key-flows)
- [Security and reliability](#security-and-reliability)
- [Testing](#testing)
- [Development phases](#development-phases)
- [Customization](#customization)
- [Status](#status)
- [Getting started](#getting-started)
- [Author](#author)

## Background

Bills are chased one by one over chat, and residents forget or delay. Contracts are handwritten, nobody is sure what a deposit was deducted for, and electricity meters are noted without evidence. Damage complaints vanish in chat groups, empty rooms are not filled quickly, and the owner does not know the real occupancy figure.

One empty room for a month is lost income. An always-current listing, scheduled viewings and automatic bills shorten vacancy and reduce arrears. Meter evidence and a transparent deposit reduce disputes.

## Roles and permissions

One client per installation, not multi-tenant. Roles are access control inside one rental business, enforced on the server. Hiding a menu in an app is never the control.

| Role | Who | Can | Cannot |
| --- | --- | --- | --- |
| **Owner** | The property owner | Everything: rooms and rates, fine and deposit policy, contract templates, users, waivers above a limit, deposit refunds, reports, backups, settings | Delete the audit log, edit a signed contract |
| **Manager** | The person running the property day to day | Manage rooms, prospects and viewings, create contracts, verify meter readings, issue and adjust bills, waive fines within a limit, handle tickets, send announcements, run the move-out inspection and propose deposit deductions | Change fine or deposit policy, refund a deposit alone, manage users, delete payments |
| **Field staff** | A caretaker or technician | See assigned tickets and the rooms involved, update ticket status with photos, take meter photos on behalf of a resident, do the move-out inspection checklist | See bills, deposits, contracts or resident identity data |
| **Resident** | A tenant with an active contract | See and pay their own bills, sign their own contract, submit meter photos, open and confirm tickets, read announcements, give move-out notice | See any other resident's data, other rooms' bills or the full tenant list |
| **Prospect** (no login) | Someone browsing the listing | See vacant rooms, request a viewing, send interest, pay a booking fee | See occupied rooms, resident data or the full address before a viewing is scheduled |

Sensitive actions (fine waiver, deposit deduction, bill adjustment, meter correction, manual payment entry, contract amendment) require a reason, are limited by role, and are written to the audit log with who, what, why and when.

## Features

**Rooms and listing**
- Rooms with a type, facilities, rate, photos and a status: vacant, reserved, occupied, maintenance; one room has only one active contract, enforced in the database.
- The public listing shows only vacant and soon-to-be-vacant rooms; the full address appears only after a viewing is scheduled.
- A room can be marked "soon vacant" once the resident has given notice, with the available-from date.
- A rental house (a whole home) uses the same model with one unit.
- A room in maintenance is hidden from the listing and cannot be reserved; the reason and expected date are shown to staff.
- Listing pages are rendered on the server with clean URLs, titles and structured data, and work on a slow phone connection.

**Prospects and viewings**
- An interest form with the desired move-in date; a viewing request picks a slot from the manager's schedule.
- A viewing slot cannot be double-booked; a missed viewing is marked and does not hold the room.
- Reserve a room with a booking fee that is held for a limited time; after the limit the room is released and the funds handled per policy (kept, credited to the first bill or refunded).
- Only one booking fee can hold a room at a time, so two prospects cannot reserve the last room together.
- Prospect pipeline: interested, viewing, booking fee, contract, move-in; a stalled prospect gets a reminder to the manager, not an automatic message to the prospect.

**Digital contract**
- A contract from a template with resident, room, rate, duration, deposit and house rules; the signed version is stored as a PDF with a content hash.
- A simple electronic signature on the phone, with the signer, time and device recorded; the contract becomes active only after the deposit and first bill are paid.
- A signed contract is immutable; renewal, a rate change and a room change create a new contract linked to the old one.
- Move-out notice with a minimum period; leaving early applies the deposit rule, and a notice given too late extends the billed period.
- Co-residents (for example a couple) on one contract, with one person responsible for payment.

**Bills, fines and deposits**
- Monthly bills are issued automatically on the contract's due date; the first month's rent is prorated for a mid-month move-in and the last month's for a mid-month move-out.
- Extra components: electricity and water from meters, parking, laundry; each component is shown separately.
- A daily late fine with a maximum and a grace period; the manager can waive a fine with a recorded reason, within a limit.
- Payment by transfer or QRIS with automatic, idempotent verification; partial payment is allocated to the oldest bill and overpayment is kept as a balance used on the next bill.
- The deposit is held separately and never mixed into revenue; on move-out, deductions are itemised (damage, arrears) with photo evidence, the owner approves, and the rest is refunded.
- A bill is never edited after payment; an error is fixed by an adjustment entry that shows in the resident's history.
- Reminders before and after the due date through the WhatsApp adapter, with templates and a log.

**Electricity and water meters**
- Residents photograph the meter each period; the manager verifies or corrects with a reason, and the photo stays with the reading.
- A reading cannot be lower than the previous one unless a meter replacement is recorded with the new starting value.
- A late reading uses an estimate from the average and is corrected in the next period without double charging.
- A shared meter is split between rooms by a stated rule (equal, or by occupants) and shown to residents.
- Optional IoT meter integration through an adapter; without it the photo flow works in full.

**Repair tickets and announcements**
- Tickets with a category, photo and priority; statuses reported, scheduled, in progress, done, confirmed by the resident.
- An urgent ticket (water leak, no power) is flagged to the manager at once; a ticket not confirmed within a day limit closes automatically, and a resident can reopen it once.
- Repair costs caused by the resident can be billed with evidence and the resident's chance to respond.
- Announcements to all residents or per floor, with read receipts and push; important announcements require confirmation.

**Occupancy and reports**
- Occupancy per month, average vacant days, aged arrears, revenue against target and repair costs.
- A 60-day vacancy forecast from contract end dates and move-out notices.
- CSV and PDF export; a monthly statement for the owner.

**Administration**
- Resident identity data is minimal, sensitive columns are encrypted, and an ID photo (if requested) is never part of the listing.
- Message templates with a log of every message sent.
- An immutable audit log filtered by user, action and date; encrypted daily backup with a documented restore.

## Benefits

**For the owner:** rooms fill quickly, bills arrive on time, deposits and meters without disputes, and a real occupancy figure.

**For residents:** clear bills and contract on the phone, tracked repairs and payment with no manual proof.

## Design reference

Two images. First `../../refrensi-design/web/landing-numba-kost-finder.png` for the listing page: a dark deep-purple header with a big white headline, a framed room photo on the right, a floating search bar (Location, Kost Type, Price Range) with an orange button; kost cards with a photo, name, location, facility icons and a monthly price; sections for favourite cities, testimonials and a call to download the app; an orange accent on buttons. Second `../../refrensi-design/web/dashboard/dashboard-shakuro-crm-contacts.png` for the manager dashboard: a light grey sidebar with grouped menus, a row of summary numbers with sparklines on top, a dense-row table with coloured status badges (Active, New, VIP), a detail card that appears from a row, and a black button for the main action. Borrowed: the search bar, room cards and purple-orange palette on the listing, and the resident table with status badges and a detail card on the dashboard.

## Architecture

```mermaid
flowchart LR
    A["Public listing<br/>Axum SSR"] --> D["Axum API"]
    B["Flutter resident app"] --> D
    C["Flutter Web manager"] --> D
    D --> E[("PostgreSQL")]
    D --> F["Task queue"] --> G["QRIS, WhatsApp, IoT adapters"]
    D --> H["Object storage<br/>photos, PDF"]
```

## Tech stack

Residents use a mix of Android and iOS phones, managers work on laptops, and prospects arrive from search engines on mobile networks. The load is small but bills and money must be accurate.

| Layer | Technology | Why |
| --- | --- | --- |
| Resident app | Flutter | One codebase for Android and iOS; camera and push for meter photos and tickets. |
| Manager dashboard | Flutter Web | Shares models and components with the resident app; tables and forms are enough. |
| Public listing page | Server-side rendering from Axum with templates | Opens fast and is indexed by search engines without shipping a full app. |
| Backend | Rust with Axum | Memory-safe and frugal on a small VPS; bill and fine calculation is strongly typed. |
| Database | PostgreSQL, one database per client | Transactions for bills, deposits and balances. Not multi-tenant. |
| Scheduled jobs | A PostgreSQL-based queue | Bill issuing, daily fines and reminders without Redis. |
| Files | S3-compatible object storage | Room photos, meters and contract PDFs. |
| Integration | QRIS, WhatsApp and IoT meters through adapters | Can be switched off by configuration. |

## Data model

Room, RoomType, Facility, Photo, Prospect, Viewing, BookingFee, Resident, Contract, ContractVersion, Signature, Deposit, DepositEntry, Bill, BillComponent, Adjustment, Payment, Fine, Meter, MeterReading, Ticket, TicketEvent, Announcement, AnnouncementRead, MessageTemplate, MessageLog, AuditLog.

## Key flows

- **Prospect:** interested, viewing, booking fee, contract signed, deposit and first bill paid, active resident. Failure branches: booking fee forfeited, viewing missed, contract rejected.
- **Bill:** issued, sent, paid, with `late` (fine), `partial` and `waived` branches; issuing is idempotent per contract and period.
- **Move-out:** notice, inspection, deposit deduction proposed, owner approval, refunded, room vacant.
- **Meter:** photo submitted, verified or corrected, charged on the next bill; a late reading is estimated and settled afterwards.
- **Ticket:** reported, scheduled, in progress, done, confirmed; unconfirmed tickets auto-close after the limit.
- **Payment callback:** received, signature verified, matched to a bill, applied; a duplicate callback is acknowledged and ignored.

## Security and reliability

- Access rights per role are checked on the server; a resident cannot read another resident's bill or contract.
- A signed contract is immutable; changes create a new version with a trail and a content hash.
- Payment callbacks are verified and idempotent; bill issuing is idempotent per contract and period; money is stored as integer rupiah.
- A room has at most one active contract and one active booking hold, enforced by database constraints, not only by code.
- Resident identity data is minimal, sensitive columns are encrypted, and an ID photo (if requested) is not part of the listing.
- Public listing pages are rate limited and expose no resident data.
- Encrypted daily PostgreSQL backup with a restore test.

## Testing

- Unit tests for rent proration, capped fines, overpayment balance, shared-meter splitting and deposit deductions.
- Concurrency tests for two prospects reserving the last room and for bills issued twice.
- Property tests for meter readings and for the invariant that payments allocated never exceed what was paid.
- Flows from viewing to move-out, including every failure branch.
- Duplicate and forged payment callback tests.
- Permission tests for every role against every sensitive endpoint, including a resident reading another resident's bill.
- The listing view on a slow network and without JavaScript.

## Development phases

1. Rooms, residents, contracts and monthly bills with payment.
2. Public listing, prospects, viewings and booking fee.
3. Meters, repair tickets, announcements and push.
4. Full digital contract, move-out deposit, occupancy and optional IoT integration.

## Customization

Business name, logo, colours, room types, facilities, rates, due date, fine rules, deposit policy, contract template and message templates, through configuration. One client per installation, not multi-tenant; an owner with several separate properties is an open question.

## Status

The project skeleton is installed and tested: a Rust Axum API (`backend/`, with a health endpoint) built with `cargo build`, tested with `cargo test` and clean under `cargo clippy`, a Flutter resident app (`resident/`) and a Flutter Web manager dashboard (`manager/`, which builds), all with passing starter tests and CI. The database schema, the task queue, the server-rendered listing, object storage and all adapters are not implemented, and none of the features above exists yet. The Android APK has not been built, because the Android SDK was not available when the skeleton was made.

## Getting started

### Requirements

- Rust stable with `cargo` (edition 2024 needs 1.85+; tested with 1.100)
- Flutter 3.44+ (stable)
- PostgreSQL 17+ (not needed by the skeleton yet)

### 1. Backend (API)

```bash
cd backend
cargo test
cargo run                    # http://localhost:8080  (health check: /healthz)
```

Configuration comes from environment variables; see `.env.example`.

### 2. Resident app

```bash
cd resident
flutter pub get
flutter run                  # needs a connected device or emulator
```

### 3. Manager dashboard (web)

```bash
cd manager
flutter pub get
flutter run -d chrome
```

### Tests

```bash
cd backend && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cd resident && flutter analyze && flutter test
cd manager && flutter analyze && flutter test && flutter build web
```

### Deployment

Containerisation is done by hand on the VPS and is not part of this repository.

## Author

**Rizky Eka Haryadi**  
[GitHub](https://github.com/Rizky28eka) · [LinkedIn](https://www.linkedin.com/in/rizky28eka/) · [Portfolio](https://heyeka.io)
