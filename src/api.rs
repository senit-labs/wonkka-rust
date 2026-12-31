// Generated from the API's contract. Do not edit: a change made here is lost
// the next time the client is generated.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{segment, Error, Page, Query, Wonkka, NO_BODY};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccessCheckCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

/// The door's answer for one person, at one moment.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccessCheck {
    /// Send it as `access_check_id` to register the check-in.
    pub id: String,
    /// Always `access_check`.
    pub object: String,
    pub location_id: String,
    /// Whether the door opens for them now.
    pub allowed: bool,
    /// Why. `membership_current` lets them in. `no_subscription`: not a member. `access_not_included`: their plan does not cover visits. `membership_not_started`: it starts later. `expired_membership`: the paid period ended, even while the plan's days to pay still run. `benefit_exhausted`: no visits left. `record_required`: the business asks for a record (a medical clearance, for example) they have not given or that expired. `inactive_subscription`: `past_due`, paused, cancelled, or held by a payment dispute. `customer_not_found`: nobody with that document or code. `ambiguous_document`: several customers share the document, so nobody is named. One of `membership_current`, `no_subscription`, `access_not_included`, `membership_not_started`, `expired_membership`, `benefit_exhausted`, `record_required`, `inactive_subscription`, `customer_not_found`, `ambiguous_document`.
    pub reason_code: String,
    /// Who it is. Null when nobody was found.
    pub customer: Option<AccessCheckCustomer>,
    /// The membership that decided it. Null when the customer has none.
    pub membership: Option<Membership>,
    /// A moment in UTC, in ISO 8601.
    pub checked_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccessCheckCreate {
    /// The document number the person shows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    /// The member's access code, as Wonkka gave it to them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_code: Option<String>,
    /// The customer's `id`, or `ext:` followed by your `external_id`, when your system already knows who it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountWorkspace {
    pub id: String,
    pub name: String,
    /// ISO 3166-1 alpha-2 country the business sells in.
    pub country: String,
    /// ISO 4217 currency of every price in the workspace.
    pub currency: String,
    pub timezone: String,
    /// The business's logo. Null when it has none.
    pub logo_url: Option<String>,
    /// The business's public site, where its customers see what it sells: on its own domain when it has one, else on Wonkka's. Null until the business publishes it.
    pub site_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountApiKey {
    pub id: String,
    pub name: String,
    /// One of `locations:read`, `products:read`, `products:write`, `customers:read`, `customers:write`, `customers.notes:read`, `customers.notes:write`, `records:read`, `records:write`, `conversations:read`, `conversations:write`, `messages:read`, `surveys:read`, `assistant.knowledge:read`, `assistant.knowledge:write`, `orders:read`, `orders:write`, `bookings:read`, `bookings:write`, `services:write`, `classes:read`, `classes:write`, `memberships:read`, `memberships:write`, `work_orders:read`, `work_orders:write`, `dining:read`, `dining:write`, `access:read`, `access:write`, `payments:read`, `payments:write`, `refunds:write`, `invoices:read`, `events:read`, `webhooks:read`, `webhooks:write`.
    pub scopes: Vec<String>,
    /// The only location the key reaches, or null when it reaches all.
    pub location_id: Option<String>,
}

/// The workspace and the API key behind a request.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    /// Always `account`.
    pub object: String,
    /// `test` for a `wk_test_` key: the sandbox, where no money moves and no real customer is written to. `live` for a `wk_live_` key. One of `live`, `test`.
    pub environment: String,
    pub workspace: AccountWorkspace,
    /// What the workspace has switched on in the locations the key reaches. An endpoint of a module that is off answers with its `*.not_enabled` error. One of `reservations`, `rentals`, `classes`, `memberships`, `access`, `commerce`, `counter`, `dining`, `work_orders`, `records`, `payments`, `staff`, `resources`, `analytics`, `advanced_catalog`, `satisfaction_surveys`, `automatic_printing`, `electronic_invoicing`.
    pub modules: Vec<String>,
    pub api_key: AccountApiKey,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetKind {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetMaintenance {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every_months: Option<i64>,
    /// Needs `every_months` too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every_reading: Option<i64>,
}

/// Something a customer brings to the business, with its history of work orders.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Asset {
    pub id: String,
    /// Always `asset`.
    pub object: String,
    pub location_id: String,
    pub customer: AssetCustomer,
    pub kind: AssetKind,
    /// How it reads, built from its kind's title fields.
    pub title: String,
    /// Its values, by the `id` of each field of its kind.
    pub values: Value,
    pub notes: Option<String>,
    pub maintenance: Option<Value>,
    /// The reading at its last visit.
    pub last_reading: Option<i64>,
    /// When its last work order was delivered.
    pub last_service_at: Option<String>,
    /// When its next maintenance is due. Null when no rule applies.
    pub next_maintenance_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetCreateMaintenance {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every_months: Option<i64>,
    /// Needs `every_months` too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every_reading: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetCreate {
    /// The location it is for. Required only when the workspace has several locations and the API key is not limited to one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// Whose it is: the customer's `id`, or `ext:` followed by your `external_id`.
    pub customer_id: String,
    pub kind_id: String,
    /// Its values, by the `id` of each field of its kind. Fields the kind does not have are left out.
    pub values: Value,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub notes: Option<Option<String>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub maintenance: Option<Option<Value>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetKindList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<AssetKind>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for AssetKindList {
    type Item = AssetKind;

    fn into_page(self) -> (Vec<AssetKind>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Asset>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for AssetList {
    type Item = Asset;

    fn into_page(self) -> (Vec<Asset>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetUpdateMaintenance {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every_months: Option<i64>,
    /// Needs `every_months` too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every_reading: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetUpdate {
    /// Another kind for it. Left out: the one it has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind_id: Option<String>,
    /// Its values, by the `id` of each field of its kind. Fields the kind does not have are left out.
    pub values: Value,
    /// Left out: as it is. Null clears it.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub notes: Option<Option<String>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub maintenance: Option<Option<Value>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssistantKnowledgeFaqsItem {
    pub id: String,
    pub question: String,
    pub answer: String,
}

/// What a location's assistant knows about the business beyond its catalog and agenda: its policies and frequent questions. An answer left empty is one the business did not write.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssistantKnowledge {
    /// Always `assistant_knowledge`.
    pub object: String,
    pub location_id: String,
    /// What the business is and does, in its own words.
    pub business_description: String,
    /// What happens when a customer cancels or does not come.
    pub cancellation_policy: String,
    /// How returns and exchanges of products work.
    pub returns_policy: String,
    /// How to get there and what to bring.
    pub arrival_instructions: String,
    /// Where else the business can be reached.
    pub alternate_contact: String,
    /// The opening hours as the business tells them, beside the ones it set in Wonkka.
    pub business_hours: String,
    /// When the assistant should leave the conversation to a person.
    pub escalation_rules: String,
    /// How the business picks a product the customer did not name exactly.
    pub product_choice: String,
    /// The questions customers ask most, each answered.
    pub faqs: Vec<AssistantKnowledgeFaqsItem>,
    /// Topics the assistant always passes to a person instead of answering, from a closed list. `discount_request`: the customer asks for a discount or a better price. `refund_or_return`: a refund, a return or an exchange. `payment_problem`: a payment that failed, was charged twice or did not arrive. `large_order`: buying wholesale or a large quantity. `custom_quote`: a quote for an event, a group or something not in the catalog. `health_question`: a health or medical question, or whether a treatment suits them. `job_or_supplier`: working at the business, selling to it or offering a partnership. One of `discount_request`, `refund_or_return`, `payment_problem`, `large_order`, `custom_quote`, `health_question`, `job_or_supplier`.
    pub handoff_topics: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssistantKnowledgeWriteFaqsItem {
    pub question: String,
    pub answer: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssistantKnowledgeWrite {
    /// What the business is and does, in its own words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_description: Option<String>,
    /// What happens when a customer cancels or does not come.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellation_policy: Option<String>,
    /// How returns and exchanges of products work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returns_policy: Option<String>,
    /// How to get there and what to bring.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrival_instructions: Option<String>,
    /// Where else the business can be reached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternate_contact: Option<String>,
    /// The opening hours as the business tells them, beside the ones it set in Wonkka.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_hours: Option<String>,
    /// When the assistant should leave the conversation to a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escalation_rules: Option<String>,
    /// How the business picks a product the customer did not name exactly.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_choice: Option<String>,
    /// The whole list of frequent questions: it replaces the one there was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faqs: Option<Vec<AssistantKnowledgeWriteFaqsItem>>,
    /// Topics the assistant always passes to a person instead of answering, from a closed list. `discount_request`: the customer asks for a discount or a better price. `refund_or_return`: a refund, a return or an exchange. `payment_problem`: a payment that failed, was charged twice or did not arrive. `large_order`: buying wholesale or a large quantity. `custom_quote`: a quote for an event, a group or something not in the catalog. `health_question`: a health or medical question, or whether a treatment suits them. `job_or_supplier`: working at the business, selling to it or offering a partnership. The list replaces the one there was; send it empty to pass none. One of `discount_request`, `refund_or_return`, `payment_problem`, `large_order`, `custom_quote`, `health_question`, `job_or_supplier`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handoff_topics: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AvailabilitySlotsItem {
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
    /// Who is free at that time, for a service that needs a professional; empty otherwise.
    pub professional_ids: Vec<String>,
    /// The units free at that time, for a service booked by unit; empty otherwise.
    pub resource_ids: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AvailabilityRentalStartsItemLengthsItem {
    /// How many periods: what `POST /bookings` takes as `stay_units`.
    pub stay_units: i64,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
    pub price: Money,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AvailabilityRentalStartsItem {
    /// The date it can start on, in the location's time zone.
    pub date: String,
    /// When it is handed over that day: what `POST /bookings` takes as `starts_at`.
    pub starts_at: String,
    /// Each length it can be rented for from that date, with its list price for all of it. It may skip one: one night can be taken or end on a closed day while two are fine.
    pub lengths: Vec<AvailabilityRentalStartsItemLengthsItem>,
}

/// The times a service can still be booked, on one day or over a few.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Availability {
    /// Always `availability`.
    pub object: String,
    pub service_id: String,
    /// The day read, or the first one of a range.
    pub date: String,
    /// The last day read: the same as `date` when one day was asked for.
    pub date_to: String,
    /// The location's time zone, which `date` is read in.
    pub timezone: String,
    pub slots: Vec<AvailabilitySlotsItem>,
    /// For a rental by dates, the period `rental_starts` counts and prices: the one asked for, or the rental's own. What `POST /bookings` takes as `stay_unit`. Null for a service booked by the hour. One of `day`, `night`, `week`, `half_month`, `month`.
    pub stay_unit: Option<String>,
    /// For a rental by dates (the service's `rental_terms`), the dates it can start on; its `slots` are empty. Lengths go up to 30 unless its minimum or the `stay_units` asked for is longer. Null for a service booked by the hour.
    pub rental_starts: Option<Vec<AvailabilityRentalStartsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlockProfessional {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlockResource {
    pub id: String,
    pub name: String,
}

/// A stretch of time the agenda takes no bookings in: a closure of the location, or time off of a professional or a unit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Block {
    pub id: String,
    /// Always `block`.
    pub object: String,
    pub location_id: String,
    /// What it closes: the whole location, one professional's agenda or one unit. One of `location`, `professional`, `resource`.
    pub scope: String,
    pub professional: Option<BlockProfessional>,
    pub resource: Option<BlockResource>,
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
    /// Why, as the customers who ask for that time are told.
    pub reason: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlockCreate {
    /// When it starts, in ISO 8601.
    pub starts_at: String,
    /// When it ends, in ISO 8601: after `starts_at`, in the future and at most a year later.
    pub ends_at: String,
    /// Only this professional's agenda. Left out with `resource_id`, the whole location closes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub professional_id: Option<String>,
    /// Only this unit. Not together with `professional_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// Why, as the customers who ask for that time are told.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Whether the classes it takes off the agenda are left for their members with a fixed slot to make up another day. `false` for the business's own holidays, when nobody gets a class back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub makeups: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlockDeleted {
    pub id: String,
    /// Always `block`.
    pub object: String,
    pub deleted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlockList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Block>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for BlockList {
    type Item = Block;

    fn into_page(self) -> (Vec<Block>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingService {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingProfessional {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingResource {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingVisit {
    pub address: String,
    /// How to find or enter it: the floor, the doorbell.
    pub details: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

/// A time a customer reserved.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Booking {
    pub id: String,
    /// Always `booking`.
    pub object: String,
    /// The booking's number, as the business and the customer read it.
    pub reference: String,
    /// Your own id for it, when your system created it through the API.
    pub external_id: Option<String>,
    pub location_id: String,
    /// `pending_payment` holds the time while the customer pays; `confirmed` is booked; `completed` already happened; `canceled` and `expired` freed the time. One of `pending_payment`, `confirmed`, `completed`, `canceled`, `expired`.
    pub status: String,
    /// An appointment with the business, or something it rents out. One of `appointment`, `rental`.
    pub kind: String,
    pub service: BookingService,
    /// Who attends it, when the service has someone.
    pub professional: Option<BookingProfessional>,
    /// The unit it takes (a court, a room), when the service is booked by unit.
    pub resource: Option<BookingResource>,
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
    /// What a rental by dates was booked in; null for any other booking. One of `day`, `night`, `week`, `half_month`, `month`.
    pub stay_unit: Option<String>,
    /// How many periods it was booked for; null for any other booking.
    pub stay_units: Option<i64>,
    pub customer: Option<BookingCustomer>,
    /// Who comes, when it is not the customer who booked.
    pub attendee_name: Option<String>,
    /// Where the business goes, for a service it gives at the customer's address. Null when the customer comes to the business.
    pub visit: Option<BookingVisit>,
    /// Whether the customer came, as the team marked it once the time started. Null while nobody said: it is not a no-show by default. One of `attended`, `no_show`.
    pub attendance: Option<String>,
    /// When the customer confirmed they are coming, from a reminder. Null until they do, and again when the booking moves to another time.
    pub customer_confirmed_at: Option<String>,
    /// What the business asks ahead to hold the time, when it asks for a deposit; null when it asks for nothing or for the full price.
    pub deposit: Option<Money>,
    /// A public page of the booking, with the links that add it to the customer's calendar.
    pub calendar_url: Option<String>,
    pub total: Money,
    /// What the business collected and still keeps, online or by hand: everything collected less `refunded`.
    pub paid: Money,
    /// What was given back to the customer, of what they had paid.
    pub refunded: Money,
    /// What is still owed: `total` less everything collected, which is `paid` plus `refunded`, and never below 0. A refund does not reopen the debt: paid in full and then refunded in full, it reads `paid` 0, `refunded` the total and `balance` 0.
    pub balance: Money,
    /// One of `whatsapp`, `dashboard`, `import`, `api`, `system`.
    pub source: String,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
    pub canceled_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingAttendance {
    /// `attended`: the customer came. `no_show`: they did not. `clear`: takes the mark back, and the booking's `attendance` reads null again. One of `attended`, `no_show`, `clear`.
    pub attendance: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingCancel {
    /// Why it is cancelled. The customer reads it.
    pub reason: String,
    /// Whether the customer is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

/// Where the business goes. Required when the service's `place` is `customer`, and not read for any other. The zones the business serves bind only what customers book on their own, so check them before booking.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingCreateVisit {
    pub address: String,
    /// How to find or enter it: the floor, the doorbell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingCreate {
    /// Your own id for the booking. Sending the same one again creates nothing new and answers with the booking already made, so a retry is safe. An id another kind of record holds, or a record outside the key's location, is refused with `request.invalid` on `external_id`; so is the same id sent for a different customer by a key without `bookings:read`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Who books: the customer's `id`, or `ext:` followed by your `external_id`. Create the customer first with `PUT /customers/{id}`.
    pub customer_id: String,
    /// Who comes, when it is not the customer who books, such as their son. The team sees the name on the booking, and the records the business asks for are that person's. The confirmation and the payment stay the customer's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attendee_name: Option<String>,
    pub service_id: String,
    /// Where the business goes. Required when the service's `place` is `customer`, and not read for any other. The zones the business serves bind only what customers book on their own, so check them before booking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visit: Option<BookingCreateVisit>,
    /// When it starts, in ISO 8601. For a rental by dates, any time of the date it starts on, in the location's time zone: its hours are the rental's own.
    pub starts_at: String,
    /// When it ends. Left out, the service's own duration decides. Not read when `stay_units` is sent. For a rental by dates, any time of the date it ends on: without `stay_unit`, the booking takes the cheapest of the periods it is sold by that goes exactly from one date to the other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<String>,
    /// How many periods of `stay_unit`, for a rental by dates (the service's `rental_terms`). Left out, they are counted from `starts_at` to `ends_at` and, without an end, it is the fewest the rental takes. Sent for anything else, the booking is refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stay_units: Option<i64>,
    /// Which of the periods the rental is sold by: the `unit` of its `rental_terms` or of one in `other_rates`, at that one's price. Left out, it is the rental's own `unit`, or the cheapest that fits when only `ends_at` is sent. Any other, or one sent for a service not rented by dates, is refused. One of `day`, `night`, `week`, `half_month`, `month`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stay_unit: Option<String>,
    /// Who attends it. Required when the service needs a professional.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub professional_id: Option<String>,
    /// The unit it takes, for a service booked by unit. Left out, the first free one is given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// A discount code of the business. One that does not exist or no longer applies refuses the booking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_code: Option<String>,
    /// How the customer pays ahead, one of the service's `payment_methods`. A booking with something to pay ahead (the service's `prepayment`, or the deposit the business asks of a customer who missed or moved bookings) then waits as `pending_payment`, and the customer gets the payment request on WhatsApp; one with nothing to pay ahead is confirmed, at that way's price. Left out, the customer pays at the place and the booking is confirmed, but only when nothing has to be paid ahead: a booking that has to be is refused with `booking.rejected`, so leaving this out never skips a prepayment. Where the location takes no payment ahead (the service's `payment_methods` is empty), such a booking is made as `pending_payment` and waits for its payment, which `GET /payments` lists, to be confirmed with `POST /payments/{id}/confirm`. One of `online`, `online_transfer`, `bank_transfer`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<String>,
    /// For a system the team operates, such as the front desk's: `true` books as the team would in the panel. The minimum notice, the booking window and the records the business requires before booking, which bind only what customers book on their own, are not applied; the deposit asked of a customer who missed or moved bookings is not asked; and `payment_method` can be left out of a booking whose service has a `prepayment`: the customer pays at the place, and the booking waits as `pending_payment` until its payment, which `GET /payments` lists, is confirmed with `POST /payments/{id}/confirm`, as when the team picks paying at the place. The panel has no way to confirm such a booking unpaid, so neither does this. Left out, `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_rules: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingGroupRejectedItem {
    /// The position of the booking in `items`, from 0.
    pub index: i64,
    /// Why it was not made, in the workspace's language.
    pub detail: String,
}

/// Several bookings made in one request.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingGroup {
    /// Always `booking_group`.
    pub object: String,
    /// The bookings made, in the order they were sent.
    pub bookings: Vec<Booking>,
    /// The bookings that were not made while others of the group were: one that lost its time to someone else just then, or that a rule checked only when it is made refused (its discount code, its payment ahead). The answer is still a 200. Empty almost always.
    pub rejected: Vec<BookingGroupRejectedItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingGroupCreate {
    /// The bookings to make, each as `POST /bookings` takes it, for one customer or several.
    pub items: Vec<BookingCreate>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Booking>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for BookingList {
    type Item = Booking;

    fn into_page(self) -> (Vec<Booking>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// What was collected. Left out, it is everything the booking still owes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingPaymentAmount {
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingPayment {
    /// How the customer paid. One of `cash`, `bank_transfer`, `card`, `other`.
    pub method: String,
    /// What was collected. Left out, it is everything the booking still owes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<BookingPaymentAmount>,
    /// Your id for the payment. Sending the same one again records nothing new, so a retry is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether the customer gets the receipt on WhatsApp. Left out, the business's own rule decides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingRepeatDatesItem {
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// `booked` carries its `booking`; `unavailable` was not booked, and `detail` says why. One of `booked`, `unavailable`.
    pub status: String,
    pub booking: Option<Booking>,
    pub detail: Option<String>,
}

/// A booking repeated on other dates, date by date.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingRepeat {
    /// Always `booking_repeat`.
    pub object: String,
    /// The booking repeated.
    pub booking_id: String,
    /// Each date asked for, in order.
    pub dates: Vec<BookingRepeatDatesItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingRepeatCreate {
    /// For a series: how often it comes back after the booking, always at the same local time. `week` and `two_weeks` keep its weekday; `month` its day of the month, or the last one of a shorter month. Send it with `count`, or send `starts_at` instead. One of `week`, `two_weeks`, `month`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every: Option<String>,
    /// With `every`: how many bookings to add, the one that is repeated aside. Dates that already passed are skipped, so an old booking repeats from the next date on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// To book it again at times of your choice, in ISO 8601: one to duplicate the booking, several for dates with no fixed interval. Send it instead of `every` and `count`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<Vec<String>>,
    /// Who attends the copies. Left out, the same person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub professional_id: Option<String>,
    /// The unit the copies take. Left out, the same one when the customer chooses the unit of that service, or the first free one when they do not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// For a system the team operates: `true` books as the team would in the panel, as in `POST /bookings`. The minimum notice, the booking window and the records the business requires are not applied. Left out, `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_rules: Option<bool>,
    /// What to do with a date that cannot be booked. Left out or `false`, none is booked and the error's `issues` say which dates and why; `true` books the others and marks that one `unavailable`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_unavailable: Option<bool>,
    /// How the customer pays each copy ahead, as in `POST /bookings`: each one with something to pay ahead waits as `pending_payment` with a payment request of its own. One of `online`, `online_transfer`, `bank_transfer`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<String>,
    /// Your own id for the repetition. Each booking gets it as its `external_id`, followed by `:` and its local start (`SERIE-12:2026-12-08T12:00`), so sending the same dates again answers with the bookings already made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingRepeatPreviewDatesItem {
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
    /// Whether the booking can be repeated then.
    pub available: bool,
    /// Why it cannot: the time is taken, outside the hours or beyond what customers may book. Null when it can.
    pub detail: Option<String>,
}

/// The dates a booking can be repeated on. Nothing is booked.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingRepeatPreview {
    /// Always `booking_repeat_preview`.
    pub object: String,
    /// The booking repeated.
    pub booking_id: String,
    /// Each date asked for, in order.
    pub dates: Vec<BookingRepeatPreviewDatesItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingRepeatPreviewCreate {
    /// For a series: how often it comes back after the booking, always at the same local time. `week` and `two_weeks` keep its weekday; `month` its day of the month, or the last one of a shorter month. Send it with `count`, or send `starts_at` instead. One of `week`, `two_weeks`, `month`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every: Option<String>,
    /// With `every`: how many bookings to add, the one that is repeated aside. Dates that already passed are skipped, so an old booking repeats from the next date on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// To book it again at times of your choice, in ISO 8601: one to duplicate the booking, several for dates with no fixed interval. Send it instead of `every` and `count`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<Vec<String>>,
    /// Who attends the copies. Left out, the same person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub professional_id: Option<String>,
    /// The unit the copies take. Left out, the same one when the customer chooses the unit of that service, or the first free one when they do not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// For a system the team operates: `true` books as the team would in the panel, as in `POST /bookings`. The minimum notice, the booking window and the records the business requires are not applied. Left out, `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_rules: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingReschedule {
    /// When it starts now, in ISO 8601. The booking keeps its length. A rental by dates moves to that date, in the location's time zone, and keeps its hours too.
    pub starts_at: String,
    /// Who attends it now. Left out, the same person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub professional_id: Option<String>,
    /// The unit it takes now. Left out, the same one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// Whether the customer is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingSettingsOpeningHoursItem {
    /// The day of the week, from 0 (Sunday) to 6 (Saturday).
    pub day_of_week: i64,
    /// When it opens, as `HH:MM` in the location's time zone.
    pub start_time: String,
    /// When it closes, as `HH:MM` in the location's time zone.
    pub end_time: String,
}

/// The rules a location takes bookings by. Free times and new bookings already follow them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookingSettings {
    /// Always `booking_settings`.
    pub object: String,
    pub location_id: String,
    /// The location's time zone, which its hours are read in.
    pub timezone: String,
    /// When the location is usually open each week. An hours change (`GET /hours-changes`) replaces it on its dates. A professional or a unit with hours of their own follows those instead, kept inside an hours change of the location on its dates.
    pub opening_hours: Vec<BookingSettingsOpeningHoursItem>,
    /// How many days ahead a booking can be made: today and this many days after it. Null: no limit.
    pub booking_window_days: Option<i64>,
    /// How long before it starts a time can still be booked. 0: any time that has not passed.
    pub min_notice_minutes: i64,
    /// Whether a time the customer picks in the chat waits for their confirmation before it is booked. A booking made through the API is booked at once.
    pub confirmation_required: bool,
    /// How many bookings of services without a professional or a unit may overlap at the location.
    pub concurrent_limit: i64,
}

/// A shift of the counter's till, from the cash it opened with to the cash counted at its close.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CashShift {
    pub id: String,
    /// Always `cash_shift`.
    pub object: String,
    pub location_id: String,
    /// `open` while the till is taking money, `closed` once its cash was counted. One of `open`, `closed`.
    pub status: String,
    /// A moment in UTC, in ISO 8601.
    pub opened_at: String,
    /// Who opened the till, by their name in the workspace.
    pub opened_by: Option<String>,
    pub closed_at: Option<String>,
    pub closed_by: Option<String>,
    /// The cash the till started with.
    pub opening_cash: Money,
    /// What the location was paid during the shift, one per thing paid: the counter's sales and charges, and the fees, bookings or classes recorded in cash, by card or otherwise, from the panel or through this API. A transfer recorded outside the counter is not in it: it is in the bank, not the drawer.
    pub sales_count: i64,
    /// What those payments took, every way of paying together.
    pub sales_total: Money,
    /// The cash there should be: opening cash, cash taken and cash added, less cash taken out. While open, as it is now.
    pub expected_cash: Money,
    /// The cash counted when the till was closed.
    pub counted_cash: Option<Money>,
    /// Counted less expected: above zero there was more cash than there should be, below zero less.
    pub difference: Option<Money>,
    /// What the team wrote when closing, such as why cash was missing.
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CashShiftDetailByMethodItem {
    /// One of `cash`, `bank_transfer`, `card`, `other`, `mercado_pago`, `cresium`, `stripe`.
    pub method: String,
    pub amount: Money,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CashShiftDetailByOriginItem {
    /// What was paid: `sale` a counter sale, `order` an order placed elsewhere, `appointment` a booking, `rental` a rented resource, `class` a class, `membership` a membership fee, `other` a payment asked for on its own. One of `sale`, `order`, `appointment`, `rental`, `class`, `membership`, `other`.
    pub origin: String,
    pub amount: Money,
    /// How many things were paid.
    pub count: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CashShiftDetailMovementsItem {
    pub id: String,
    /// One of `in`, `out`.
    pub kind: String,
    pub amount: Money,
    pub reason: String,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

/// A till shift with what it took by each way of paying and by what it paid, and the cash moved by hand.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CashShiftDetail {
    pub id: String,
    /// Always `cash_shift`.
    pub object: String,
    pub location_id: String,
    /// `open` while the till is taking money, `closed` once its cash was counted. One of `open`, `closed`.
    pub status: String,
    /// A moment in UTC, in ISO 8601.
    pub opened_at: String,
    /// Who opened the till, by their name in the workspace.
    pub opened_by: Option<String>,
    pub closed_at: Option<String>,
    pub closed_by: Option<String>,
    /// The cash the till started with.
    pub opening_cash: Money,
    /// What the location was paid during the shift, one per thing paid: the counter's sales and charges, and the fees, bookings or classes recorded in cash, by card or otherwise, from the panel or through this API. A transfer recorded outside the counter is not in it: it is in the bank, not the drawer.
    pub sales_count: i64,
    /// What those payments took, every way of paying together.
    pub sales_total: Money,
    /// The cash there should be: opening cash, cash taken and cash added, less cash taken out. While open, as it is now.
    pub expected_cash: Money,
    /// The cash counted when the till was closed.
    pub counted_cash: Option<Money>,
    /// Counted less expected: above zero there was more cash than there should be, below zero less.
    pub difference: Option<Money>,
    /// What the team wrote when closing, such as why cash was missing.
    pub notes: Option<String>,
    /// What the shift took by each way of paying: as it was counted once closed, as it is now while open. `mercado_pago`, `cresium` and `stripe` are payments the buyer made live on screen through the business's Mercado Pago, Cresium or Stripe account (QR, checkout link, CVU transfer); they never count as cash in the drawer.
    pub by_method: Vec<CashShiftDetailByMethodItem>,
    /// What the shift took by what it paid: as it was counted once closed, as it is now while open.
    pub by_origin: Vec<CashShiftDetailByOriginItem>,
    /// Cash the team added by hand.
    pub cash_in: Money,
    /// Cash the team took out by hand.
    pub cash_out: Money,
    /// Cash added or taken out by hand, newest first.
    pub movements: Vec<CashShiftDetailMovementsItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CashShiftList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<CashShift>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for CashShiftList {
    type Item = CashShift;

    fn into_page(self) -> (Vec<CashShift>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// A group of products in a location's catalog.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Category {
    pub id: String,
    /// Always `category`.
    pub object: String,
    pub location_id: String,
    pub name: String,
    pub description: Option<String>,
    /// Whether the catalog still lists it.
    pub active: bool,
    /// Where the business put it in the catalog, lowest first.
    pub position: i64,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CategoryList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Category>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for CategoryList {
    type Item = Category;

    fn into_page(self) -> (Vec<Category>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckInCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

/// One entry of a customer to a location.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckIn {
    pub id: String,
    /// Always `check_in`.
    pub object: String,
    pub location_id: String,
    /// `valid` came in with their membership; `override` was let in by the team though the door refused; `voided` was set aside and never counted. One of `valid`, `override`, `voided`.
    pub status: String,
    pub customer: CheckInCustomer,
    /// The membership the visit counts on, when there is one.
    pub membership_id: Option<String>,
    pub access_check_id: Option<String>,
    pub override_reason: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub checked_in_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckInCreate {
    /// The `id` of the access check that let them in.
    pub access_check_id: String,
    /// Why someone the door refused is let in anyway. Required for a check that was not `allowed`; such a check-in spends no visit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_reason: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckInList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<CheckIn>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for CheckInList {
    type Item = CheckIn;

    fn into_page(self) -> (Vec<CheckIn>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassCancel {
    /// Why it is cancelled. Everyone enrolled reads it.
    pub reason: String,
    /// Whether everyone enrolled is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customers: Option<bool>,
    /// Whether every member with a fixed slot in it keeps the class to make up another day. Left out, they do.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub makeups: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<ClassSession>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for ClassList {
    type Item = ClassSession;

    fn into_page(self) -> (Vec<ClassSession>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassScheduleService {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassScheduleProfessional {
    pub id: String,
    pub name: String,
}

/// A class's weekly schedule: the days and time it runs. Its classes are written ahead from it, and members keep their fixed days on it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassSchedule {
    pub id: String,
    /// Always `class_schedule`.
    pub object: String,
    pub location_id: String,
    pub service: ClassScheduleService,
    pub professional: Option<ClassScheduleProfessional>,
    /// The days it runs, from 0 (Sunday) to 6 (Saturday).
    pub weekdays: Vec<i64>,
    /// When it starts, as `HH:MM` in `timezone`.
    pub start_time: String,
    pub duration_minutes: i64,
    pub capacity: i64,
    pub timezone: String,
    pub starts_on: String,
    /// The last day it runs. Null while it has no end.
    pub ends_on: Option<String>,
    /// One of `active`, `ended`.
    pub status: String,
    /// When its next class starts. Null when none is ahead.
    pub next_class_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassScheduleList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<ClassSchedule>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for ClassScheduleList {
    type Item = ClassSchedule;

    fn into_page(self) -> (Vec<ClassSchedule>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassServiceScheduledPrice {
    pub price: Money,
    /// The day it holds from, as `YYYY-MM-DD` in the location's time zone.
    pub effective_on: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassServiceProfessionalsItem {
    pub id: String,
    pub name: String,
}

/// A group class of the catalog, with what a seat costs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassService {
    pub id: String,
    /// Always `class_service`.
    pub object: String,
    pub location_id: String,
    pub name: String,
    /// Other names customers use for it; the WhatsApp assistant understands them and its search finds it by them. Up to 8, 40 characters each.
    pub alternate_names: Vec<String>,
    pub description: Option<String>,
    pub duration_minutes: Option<i64>,
    /// How many people a session takes, unless one says otherwise.
    pub capacity: Option<i64>,
    /// What a single class costs today.
    pub price: Money,
    /// What a trial class costs. Null when the class offers none.
    pub trial_price: Option<Money>,
    /// The next list price the business scheduled, which a class for that day or later already costs. Null when none is scheduled.
    pub scheduled_price: Option<ClassServiceScheduledPrice>,
    /// Whether a session must have someone assigned to give it.
    pub requires_professional: bool,
    /// Who can give the class.
    pub professionals: Vec<ClassServiceProfessionalsItem>,
    /// Whether the business still offers it.
    pub active: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassServiceList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<ClassService>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for ClassServiceList {
    type Item = ClassService;

    fn into_page(self) -> (Vec<ClassService>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// The class that is given, as the catalog names it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassSessionService {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassSessionProfessional {
    pub id: String,
    pub name: String,
}

/// How full the class is right now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassSessionSeats {
    pub capacity: i64,
    /// Seats nobody else can take: people enrolled, and seats members keep with their fixed schedule.
    pub taken: i64,
    /// People in line for a seat that frees up.
    pub waitlisted: i64,
    /// Seats one more person can still take.
    pub available: i64,
}

/// One session of a group class, on a date, with its seats.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassSession {
    pub id: String,
    /// Always `class_session`.
    pub object: String,
    pub location_id: String,
    /// `scheduled` is on; `canceled` will not happen. One of `scheduled`, `canceled`.
    pub status: String,
    /// The class that is given, as the catalog names it.
    pub service: ClassSessionService,
    /// Who gives it, when someone is assigned.
    pub professional: Option<ClassSessionProfessional>,
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
    /// The weekly schedule the class comes from (`GET /class-schedules`). Null for a class added on its own.
    pub schedule_id: Option<String>,
    /// What one seat costs that day, taken as a single class (`kind: single`).
    pub price: Money,
    /// What a trial class costs, when the class offers one. Null when it does not.
    pub trial_price: Option<Money>,
    /// How full the class is right now.
    pub seats: ClassSessionSeats,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
    pub canceled_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversationCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

/// Who the business is talking to.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversationContact {
    /// How the panel names the chat: the name the business saved the contact under, else the customer's name, their WhatsApp profile name or their number.
    pub name: String,
    /// In E.164 format. Null when WhatsApp hides it.
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversationHeldBy {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversationResponsible {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversationLabelsItem {
    pub id: String,
    pub name: String,
    pub color: String,
}

/// A contact's WhatsApp chat with the business as the panel's inbox lists it: who has it and whether it waits for a person. What was said is under its messages.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Conversation {
    pub id: String,
    /// Always `conversation`.
    pub object: String,
    pub location_id: String,
    /// The customer the contact is. Null while they are not one yet.
    pub customer: Option<ConversationCustomer>,
    /// Who the business is talking to.
    pub contact: ConversationContact,
    /// `automated` while the assistant answers, `handoff` once it is the team's (the assistant asked for a person, or someone took it), and `resolved` after the team closed it. A resolved conversation the customer writes to again is `automated` again. One of `automated`, `handoff`, `resolved`.
    pub status: String,
    /// Who answers the customer right now. `team` while a person holds the conversation, and always where the assistant is switched off. One of `assistant`, `team`.
    pub handled_by: String,
    /// The person of the team who took the conversation in the panel. Null when nobody did.
    pub held_by: Option<ConversationHeldBy>,
    /// Until when the assistant stays out of the conversation; it moves on with each reply of the team. Null when there is no hold.
    pub hold_until: Option<String>,
    /// Why the conversation waits for a person nobody has taken yet: the customer `requested` one, a `failure` on our side, they tapped to `reschedule` or `cancel` while a person had the chat, or what they asked went `unanswered`. Null otherwise. One of `requested`, `failure`, `reschedule`, `cancel`, `unanswered`.
    pub handoff_reason: Option<String>,
    /// Who follows the case until it is resolved. Unlike `held_by`, it does not end with the hold.
    pub responsible: Option<ConversationResponsible>,
    /// The labels the team put on the contact.
    pub labels: Vec<ConversationLabelsItem>,
    /// How many of the customer's messages the person who created the API key has not read in the panel yet, up to 100. Null inside an event, which nobody in particular reads.
    pub unread: Option<i64>,
    /// Whether the customer wrote in the last 24 hours. Only then does WhatsApp take a free-text message, so only then can one be sent here.
    pub service_window_open: bool,
    /// When that window closes. Null when it is closed.
    pub service_window_closes_at: Option<String>,
    /// When the conversation last moved.
    pub last_message_at: String,
    /// Who sent the last message, when it is known. One of `customer`, `assistant`, `team`.
    pub last_message_from: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversationList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Conversation>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for ConversationList {
    type Item = Conversation;

    fn into_page(self) -> (Vec<Conversation>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerDocument {
    pub r#type: String,
    pub number: String,
}

/// Someone the business serves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Customer {
    pub id: String,
    /// Always `customer`.
    pub object: String,
    /// Your own id for the customer. Unique in the workspace. Use it to address the customer as `ext:<external_id>`.
    pub external_id: Option<String>,
    pub name: Option<String>,
    /// In E.164 format.
    pub phone: Option<String>,
    pub email: Option<String>,
    /// The customer's identity document, when known.
    pub document: Option<CustomerDocument>,
    pub default_address: Option<String>,
    /// Whether the customer asked to stop receiving automated WhatsApp messages.
    pub whatsapp_opted_out: bool,
    /// Where the customer came from: they wrote on WhatsApp, the team added them in the panel (`dashboard`) or at the counter for a delivery, a spreadsheet import, this API, or Wonkka itself. One of `whatsapp`, `dashboard`, `counter`, `import`, `api`, `system`.
    pub source: String,
    /// Whether the customer can still take a trial class (`kind: trial`), where a class offers one: they have not taken theirs and were never a member.
    pub trial_class_available: bool,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerInsightsUnpaid {
    /// How many past operations are still owed.
    pub count: i64,
    pub total: Money,
}

/// What a location knows about a customer from their history, as the panel's customer sheet shows it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerInsights {
    /// Always `customer_insights`.
    pub object: String,
    pub customer_id: String,
    /// The location these figures were counted at.
    pub location_id: String,
    /// Where the customer stands: `first_visit` has not come yet, `new` came a few times, `regular` keeps coming, and `lapsed` has been away for longer than they usually are. One of `first_visit`, `new`, `regular`, `lapsed`.
    pub segment: String,
    /// Whether Wonkka's automatic WhatsApp messages reach the customer at this location: `reachable`; `no_phone`; `opted_out`, they asked not to be written to; `not_allowed`, the business limited who the assistant talks to and they are left out; `automations_off`, the assistant is switched off. One of `reachable`, `no_phone`, `opted_out`, `not_allowed`, `automations_off`.
    pub whatsapp_status: String,
    /// Bookings, rentals and classes that already started and the customer kept.
    pub visits: i64,
    /// Visits the customer was marked absent from.
    pub no_shows: i64,
    /// Bookings and classes that were cancelled, by anyone.
    pub canceled: i64,
    /// The share of started visits the customer came to, from 0 to 1. Null before any.
    pub attendance_rate: Option<f64>,
    /// What the customer paid the location so far.
    pub spent: Money,
    /// Past operations with a price and no payment recorded. Null when nothing is owed, or the location does not record payments.
    pub unpaid: Option<CustomerInsightsUnpaid>,
    pub first_visit_at: Option<String>,
    pub last_visit_at: Option<String>,
    /// When their next booking, rental or class starts. Null when none is ahead.
    pub next_visit_at: Option<String>,
    /// Null until the customer came at least twice.
    pub average_days_between_visits: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Customer>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for CustomerList {
    type Item = Customer;

    fn into_page(self) -> (Vec<Customer>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerLoyaltyCardsItemRewardsItem {
    pub code: String,
    /// `reserved` is held by a purchase waiting for its payment; `voided` was taken back by the business. One of `available`, `reserved`, `redeemed`, `expired`, `voided`.
    pub status: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerLoyaltyCardsItem {
    pub program_id: String,
    pub program_name: String,
    pub stamps: i64,
    pub stamps_required: i64,
    /// Its rewards: each is a personal discount code, good at any checkout that takes a code (`discount_code` when quoting or creating an order).
    pub rewards: Vec<CustomerLoyaltyCardsItemRewardsItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerLoyalty {
    /// Always `customer_loyalty`.
    pub object: String,
    pub customer_id: String,
    pub cards: Vec<CustomerLoyaltyCardsItem>,
}

/// What the team keeps written about a customer. Private to the team: never shown to the customer or to the assistant.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerNotes {
    /// Always `customer_notes`.
    pub object: String,
    pub customer_id: String,
    /// Null when the team keeps none.
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerNotesWrite {
    /// The notes as they should read from now on: they replace what was there. `null` or an empty text clears them.
    pub notes: Option<String>,
}

/// Whose it is. Their name and phone are read from `GET /customers/{id}`, with its own scope.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerRecordCustomer {
    pub id: String,
    pub external_id: Option<String>,
}

/// The record type.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerRecordType {
    pub id: String,
    /// What the business calls it. Null when the type is `restricted`.
    pub name: Option<String>,
    /// Whether only some of the team may read its records. Its name then stays out of the API.
    pub restricted: bool,
}

/// That a customer has a record: which, from when and until when. What it says, its files and its signature are never part of the API.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerRecord {
    pub id: String,
    /// Always `customer_record`.
    pub object: String,
    pub location_id: String,
    /// Whose it is. Their name and phone are read from `GET /customers/{id}`, with its own scope.
    pub customer: CustomerRecordCustomer,
    /// Who it is about, when it is someone the customer books for, such as their son. Null: the customer themselves.
    pub attendee_name: Option<String>,
    /// The record type.
    pub r#type: CustomerRecordType,
    /// The visit it was written for, when there is one.
    pub booking_id: Option<String>,
    /// One of `valid`, `expiring`, `expired`.
    pub standing: String,
    /// Whether it was signed. A signed record never changes.
    pub signed: bool,
    /// Whether the customer filled it in from a link.
    pub filled_by_customer: bool,
    /// The date on the record.
    pub recorded_at: String,
    /// When it stops being valid. Null: never.
    pub expires_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerRecordList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<CustomerRecord>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for CustomerRecordList {
    type Item = CustomerRecord;

    fn into_page(self) -> (Vec<CustomerRecord>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// The record type.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerRecordStandingTypesItemType {
    pub id: String,
    /// What the business calls it. Null when the type is `restricted`.
    pub name: Option<String>,
    /// Whether only some of the team may read its records. Its name then stays out of the API.
    pub restricted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerRecordStandingTypesItemOpenRequest {
    pub id: String,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub expires_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerRecordStandingTypesItem {
    /// The record type.
    pub r#type: CustomerRecordStandingTypesItemType,
    /// Whether a booking or the door asks for it.
    pub required: bool,
    /// `missing`: never given. `valid`. `expiring`: valid, with 15 days or less left. `expired`. Null for a type written on each visit, which nobody owes. One of `missing`, `valid`, `expiring`, `expired`.
    pub standing: Option<String>,
    /// When the one that lasts longest stops being valid, or stopped. Null when there is none or it never expires.
    pub expires_at: Option<String>,
    /// The link the customer has and did not answer yet, if any. `POST /record-requests` gives its `url` again.
    pub open_request: Option<CustomerRecordStandingTypesItemOpenRequest>,
}

/// How a customer stands with each record the business keeps.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerRecordStanding {
    /// Always `customer_record_standing`.
    pub object: String,
    pub customer_id: String,
    /// Who it is about, when it is someone the customer books for, such as their son. Null: the customer themselves.
    pub attendee_name: Option<String>,
    pub location_id: String,
    pub types: Vec<CustomerRecordStandingTypesItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerWriteDocument {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    pub number: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomerWrite {
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub name: Option<Option<String>>,
    /// In E.164 format.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub phone: Option<Option<String>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub email: Option<Option<String>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub document: Option<Option<CustomerWriteDocument>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub default_address: Option<Option<String>>,
    /// Send `true` to record that the customer asked not to be written to: Wonkka stops its automatic WhatsApp messages to them. It cannot be cleared here: writing again is the customer's own decision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whatsapp_opted_out: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeliveryOptionsZonesItem {
    /// Send it as `fulfillment.delivery_zone_id`.
    pub id: String,
    pub name: String,
    /// The zone's own delivery fee. Null when it has none and the general fee applies.
    pub fee: Option<Money>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeliveryOptionsSlotsItem {
    /// Send it as `fulfillment.delivery_slot_id`.
    pub id: String,
    pub name: String,
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
    /// What a delivery in it costs, for the zone asked about. Null when the slot does not go to that zone.
    pub fee: Option<Money>,
    /// Deliveries it takes that day. Null is no limit.
    pub capacity: Option<i64>,
    /// Deliveries already in it.
    pub booked: i64,
    /// `open` takes the order. `full` reached its limit. `over` already ended. `closed`: the business is closed then. `not_here`: it does not go to that zone. `closed_for_orders`: too close to its start. One of `open`, `full`, `over`, `closed`, `not_here`, `closed_for_orders`.
    pub status: String,
}

/// Where and when a location delivers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeliveryOptions {
    /// Always `delivery_options`.
    pub object: String,
    pub location_id: String,
    /// The day the slots are read for. Null when the business has no delivery slots.
    pub date: Option<String>,
    /// The location's time zone, which `date` is read in.
    pub timezone: String,
    /// The zones the business delivers to. Empty when it drew none.
    pub zones: Vec<DeliveryOptionsZonesItem>,
    /// The delivery slots that run that day, earliest first. Empty when the business delivers at any time.
    pub slots: Vec<DeliveryOptionsSlotsItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningSettingsCover {
    pub name: String,
    pub price: Money,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningSettingsTips {
    /// Whether a tip is suggested when a table is charged.
    pub suggested: bool,
    /// The percentages suggested, none of them chosen.
    pub percents: Vec<i64>,
    /// The least a tip must be, where the country's law sets one: a payment with less is refused. Null elsewhere.
    pub minimum_percent: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningSettingsKitchen {
    pub open: bool,
    /// When it stops taking orders, or takes them again. Null when that is not known.
    pub changes_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningSettingsWaitersItem {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningSettingsAreasItem {
    pub id: String,
    pub name: String,
    pub outdoors: bool,
    pub covered: bool,
    pub heated: bool,
    /// Whether a customer may ask to sit there.
    pub bookable: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningSettingsReservations {
    /// Whether customers can reserve a table.
    pub enabled: bool,
    /// How long a table is kept for whoever reserved it.
    pub duration_minutes: i64,
    /// The largest group that reserves on its own; the team arranges a bigger one.
    pub max_guests: i64,
    /// How long before it a time can still be reserved.
    pub notice_minutes: i64,
    /// How many days ahead a table can be reserved.
    pub days_ahead: i64,
    /// What the business asks per person to keep a table, taken off the bill. Null when it asks nothing.
    pub deposit_per_guest: Option<Money>,
    /// A customer who cancels this many hours before gets the deposit back. Null: it is not returned.
    pub refund_hours: Option<i64>,
}

/// How a location's dining room works.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningSettings {
    /// Always `dining_settings`.
    pub object: String,
    pub location_id: String,
    /// The location's time zone, which its hours are read in.
    pub timezone: String,
    /// What each person who pays it is charged with a table's first order. Null when none is charged. Wonkka adds it by itself: never send it as an item.
    pub cover: Option<DiningSettingsCover>,
    /// Whether an order a diner sends from the table's QR is paid before it goes to the kitchen.
    pub pay_ahead: bool,
    pub tips: DiningSettingsTips,
    /// Whether the kitchen takes orders now. Null when it keeps no hours of its own.
    pub kitchen: Option<DiningSettingsKitchen>,
    /// Who serves tables, for a bill and its tips.
    pub waiters: Vec<DiningSettingsWaitersItem>,
    /// The parts of the room with tables.
    pub areas: Vec<DiningSettingsAreasItem>,
    pub reservations: DiningSettingsReservations,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningTableFloor {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningTableArea {
    pub id: String,
    pub name: String,
}

/// A table of the dining room.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningTable {
    pub id: String,
    /// Always `table`.
    pub object: String,
    pub location_id: String,
    /// Its name or number, as the team and its QR say it.
    pub name: String,
    /// How many people it sits.
    pub seats: i64,
    pub floor: DiningTableFloor,
    /// The part of the room it is in: a zone, the bar, or its floor when it is in none. Null when nothing says.
    pub area: Option<DiningTableArea>,
    /// What it needs now, the most urgent first: `new_order` has an order nobody accepted, `calling` asked for someone, `bill_requested` asked for the bill, `ready` has dishes to bring, `taken` is in use and needs nothing, and `free` has no open bill. One of `free`, `taken`, `new_order`, `calling`, `bill_requested`, `ready`.
    pub status: String,
    /// Its open bill. Null while it is free.
    pub bill_id: Option<String>,
    /// The next reservation the team gave this table, when it is within three hours.
    pub next_reservation_id: Option<String>,
    /// The digital menu for this table, which its QR opens: an order sent from it goes on the table's bill. Null when the business has no site.
    pub menu_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiningTableList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<DiningTable>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for DiningTableList {
    type Item = DiningTable;

    fn into_page(self) -> (Vec<DiningTable>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCodeDiscount {
    /// One of `percentage`, `fixed`.
    pub r#type: String,
    /// The share taken off, for `percentage`: 10 is 10%.
    pub percent: Option<f64>,
    /// The amount taken off the order, for `fixed`.
    pub amount: Option<Money>,
}

/// A code a customer types to get a discount.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCode {
    pub id: String,
    /// Always `discount_code`.
    pub object: String,
    /// What the customer types, in upper case.
    pub code: String,
    pub description: Option<String>,
    /// Only an `active` code can be used. One of `draft`, `active`, `inactive`, `archived`.
    pub status: String,
    pub discount: DiscountCodeDiscount,
    /// The most it takes off one order; null is no cap.
    pub max_discount: Option<Money>,
    /// What the order must add up to; null is any amount.
    pub min_subtotal: Option<Money>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    /// How many times it can be used in all; null is no limit.
    pub max_uses: Option<i64>,
    pub max_uses_per_customer: Option<i64>,
    /// Purchases that were confirmed with it.
    pub uses: i64,
    /// `all` is anyone, `first_purchase` only who never bought, and `selected` the customers the business picked. One of `all`, `first_purchase`, `selected`.
    pub eligibility: String,
    /// Whether the assistant may offer it; otherwise the customer has to know it.
    pub public: bool,
}

/// The amount it takes off the order. Send this or `percent`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCodeCreateAmount {
    pub amount: i64,
    /// Must be the workspace's currency.
    pub currency: String,
}

/// The most it takes off one order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCodeCreateMaxDiscount {
    pub amount: i64,
    /// Must be the workspace's currency.
    pub currency: String,
}

/// What the order must add up to.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCodeCreateMinSubtotal {
    pub amount: i64,
    /// Must be the workspace's currency.
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCodeCreate {
    /// Letters, digits, `-` and `_`. Stored in upper case; unique in the workspace.
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The share it takes off, from 0.01 to 100. Send this or `amount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<f64>,
    /// The amount it takes off the order. Send this or `percent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<DiscountCodeCreateAmount>,
    /// The most it takes off one order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_discount: Option<DiscountCodeCreateMaxDiscount>,
    /// What the order must add up to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_subtotal: Option<DiscountCodeCreateMinSubtotal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses_per_customer: Option<i64>,
    /// Only for customers who never bought. Left out, anyone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_purchase_only: Option<bool>,
    /// Whether the assistant may offer it. Left out, it may; send `false` for a code only whoever has it knows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public: Option<bool>,
    /// The ways of paying it is good for. Left out, any. One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_methods: Option<Vec<String>>,
    /// The products it discounts: each one's `id`, or `ext:` followed by your `external_id`. Left out with `category_ids`, everything.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCodeList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<DiscountCode>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for DiscountCodeList {
    type Item = DiscountCode;

    fn into_page(self) -> (Vec<DiscountCode>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCodeValidateItemsItem {
    /// The product's `id`, or `ext:` followed by your `external_id`.
    pub product_id: String,
    pub quantity: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCodeValidate {
    pub code: String,
    /// Who would use it: the customer's `id`, or `ext:` followed by your `external_id`.
    pub customer_id: String,
    pub items: Vec<DiscountCodeValidateItemsItem>,
    /// How the customer would pay; some codes are good for some ways only. One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<String>,
}

/// Whether a customer can use a discount code on some products.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscountCodeValidation {
    /// Always `discount_code_validation`.
    pub object: String,
    pub code: String,
    pub valid: bool,
    /// Why it cannot be used, when `valid` is false. `not_found`: no such code. `inactive`: switched off. `not_started` and `expired`: outside its dates. `minimum_not_reached`: the products add up to too little. `payment_method`: not for that way of paying. `not_eligible`: not for this customer. `limit_reached`: used up. `not_applicable`: none of the products take it. One of `not_found`, `inactive`, `not_started`, `expired`, `minimum_not_reached`, `payment_method`, `not_eligible`, `limit_reached`, `not_applicable`, `gift_card_used`.
    pub reason: Option<String>,
    /// The reason as the customer is told, in the business's language.
    pub message: Option<String>,
    /// What the products add up to at their list prices.
    pub subtotal: Money,
    /// What the code would take off these products; 0 when it is not valid. An order's promotions may save more, and then the code is set aside: `POST /orders/quote` says what an order really pays.
    pub discount: Money,
}

/// A chargeback: a customer contested a card payment with their bank. It is answered in the provider's own dashboard; the payment keeps its history.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dispute {
    pub id: String,
    /// Always `dispute`.
    pub object: String,
    pub payment_id: String,
    pub location_id: String,
    /// `open` waits for the bank's decision; `won` gave the money back to the business; `lost` kept it with the customer. One of `open`, `won`, `lost`.
    pub status: String,
    /// What the customer contested.
    pub amount: Money,
    /// Why, as the provider reports it.
    pub reason: Option<String>,
    /// Until when the business can send its evidence, in the provider's own dashboard. Null when the provider set no deadline.
    pub evidence_due_at: Option<String>,
    /// When the provider reported the chargeback.
    pub opened_at: String,
    pub resolved_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisputeList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Dispute>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for DisputeList {
    type Item = Dispute;

    fn into_page(self) -> (Vec<Dispute>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentClassSessionService {
    pub id: String,
    pub name: String,
}

/// The class the seat is in.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentClassSession {
    pub id: String,
    pub service: EnrollmentClassSessionService,
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

/// A customer's seat in a class.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Enrollment {
    pub id: String,
    /// Always `enrollment`.
    pub object: String,
    /// The enrollment's number, as the business and the customer read it. Null while the person only waits in line.
    pub reference: Option<String>,
    pub location_id: String,
    /// `enrolled` has a seat; `waitlisted` is in line for one; `canceled` gave it up. One of `enrolled`, `waitlisted`, `canceled`.
    pub status: String,
    /// The class the seat is in.
    pub class_session: EnrollmentClassSession,
    pub customer: EnrollmentCustomer,
    /// How many seats the customer took.
    pub seats: i64,
    /// Whether it is the customer's trial class.
    pub trial: bool,
    /// Whether the team marked that the customer did not come. The same as `attendance: no_show`.
    pub no_show: bool,
    /// Whether the customer came. `no_show`: the team marked them absent. `attended`: the class started and nobody marked them absent. Wonkka keeps only who was absent from a class, so `attended` is what every started class reads until someone is marked `no_show`: it does not mean anyone checked them in. Null while the class has not started, and for a place that is waiting or cancelled. One of `attended`, `no_show`.
    pub attendance: Option<String>,
    /// Since when they wait in line, which is their place in it. Null for a seat taken right away.
    pub waitlisted_at: Option<String>,
    /// Until when the seat that freed up is kept for them, while they are `waitlisted` and were offered it. Null when no offer is open.
    pub offer_expires_at: Option<String>,
    /// Why the team cancelled it, in their words. Null when it is not cancelled, and when the customer gave it up or it ended by itself.
    pub cancellation_reason: Option<String>,
    /// The membership that pays for the seat, when the customer's plan covers it.
    pub membership_id: Option<String>,
    pub total: Money,
    /// What the business collected and still keeps, online or by hand: everything collected less `refunded`.
    pub paid: Money,
    /// What was given back to the customer, of what they had paid.
    pub refunded: Money,
    /// What is still owed: `total` less everything collected, which is `paid` plus `refunded`, and never below 0. A refund does not reopen the debt: paid in full and then refunded in full, it reads `paid` 0, `refunded` the total and `balance` 0.
    pub balance: Money,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
    pub canceled_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentAttendance {
    /// `no_show`: they did not come, which gives the seat back. `attended` and `clear` do the same thing: both take that mark off. Wonkka keeps only who was absent from a class, so there is no separate "came" mark to set or to clear, and the enrollment's `attendance` reads `attended` afterwards. One of `attended`, `no_show`, `clear`.
    pub attendance: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentCancel {
    /// Why it is cancelled. The customer reads it.
    pub reason: String,
    /// Whether the customer is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
    /// For a member's class from their fixed days: `true` leaves it to make up another day, `false` does not. Left out, the plan's rules decide.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub makeup: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentCreate {
    /// Who takes the seat: the customer's `id`, or `ext:` followed by your `external_id`. Create the customer first with `PUT /customers/{id}`.
    pub customer_id: String,
    /// The class, from `GET /classes`.
    pub class_session_id: String,
    /// `single` is one class at the class's price that day. `trial` is the customer's trial class, at the trial price, where the class offers one and they have not taken theirs. `makeup` seats a member in place of a class of their fixed schedule they skipped (`makeup_of_class_session_id`), covered by their plan. `membership` seats a member with their plan in a class outside their fixed schedule: it takes one use of the benefit that covers the class, of that class's week or of the period, and charges nothing. Left out, `single`. One of `single`, `trial`, `makeup`, `membership`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// With `kind: makeup`, the class the member skipped and makes up here: a `class_session_id` of their membership's `makeups`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub makeup_of_class_session_id: Option<String>,
    /// With `kind: membership`, the membership whose plan pays for the seat. Left out, the customer's membership that covers the class.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_id: Option<String>,
    /// What to do when the class is full: `true` puts the customer in line (`status: waitlisted`), and Wonkka offers them the seat on WhatsApp when one frees up. Left out, a full class answers `enrollment.rejected`. With `kind: membership` the plan has to cover the class now, and its use is taken, checked again, when they take the seat they are offered. A trial class and a make-up never wait in line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waitlist: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Enrollment>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for EnrollmentList {
    type Item = Enrollment;

    fn into_page(self) -> (Vec<Enrollment>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentMove {
    /// The class they come to instead: another session of the same class, from `GET /classes`.
    pub class_session_id: String,
}

/// What was collected. Left out, it is everything the enrollment still owes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentPaymentAmount {
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrollmentPayment {
    /// How the customer paid. One of `cash`, `bank_transfer`, `card`, `other`.
    pub method: String,
    /// What was collected. Left out, it is everything the enrollment still owes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<EnrollmentPaymentAmount>,
    /// Your id for the payment. Sending the same one again records nothing new, so a retry is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether the customer gets the receipt on WhatsApp. Left out, the business's own rule decides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ErrorIssuesItem {
    /// The parameter or field that is wrong.
    pub path: String,
    pub message: String,
}

/// Why a request failed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ErrorBody {
    /// A stable identifier for the error. Branch on this, never on `message`. One of `auth.missing_key`, `auth.invalid_key`, `auth.revoked_key`, `auth.expired_key`, `auth.invalid_token`, `auth.insufficient_scope`, `location.required`, `location.not_found`, `location.forbidden`, `product.not_found`, `product.cannot_delete`, `product.stock_not_counted`, `product.stock_out_of_range`, `product_option.rejected`, `advanced_catalog.required`, `discount_code.rejected`, `order.undo_expired`, `order.cannot_reschedule`, `order.cannot_delay`, `order.not_found`, `booking.rejected`, `booking.cannot_cancel`, `booking.cannot_reschedule`, `booking.cannot_extend`, `booking.attendance_rejected`, `professional.not_found`, `block.not_found`, `block.rejected`, `assistant_knowledge.rejected`, `hours_change.not_found`, `dining.not_enabled`, `table_bill.not_found`, `table_bill.closed`, `table_bill.rejected`, `table_bill.order_rejected`, `table_bill.payment_rejected`, `table_bill.cannot_close`, `table_reservation.not_found`, `table_reservation.rejected`, `table_reservation.cannot_cancel`, `hours_change.rejected`, `bookings.not_enabled`, `service.not_found`, `class.not_found`, `enrollment.not_found`, `gift_card.not_found`, `gift_card.rejected`, `membership.not_found`, `enrollment.rejected`, `enrollment.cannot_cancel`, `classes.not_enabled`, `membership.rejected`, `membership.cannot_cancel`, `work_orders.not_enabled`, `work_order.not_found`, `work_order.rejected`, `work_order.stale`, `work_order.payment_rejected`, `work_order_item.not_found`, `work_order_stage.not_found`, `asset.not_found`, `asset.rejected`, `memberships.not_enabled`, `membership.cannot_pause`, `membership.cannot_resume`, `membership.cannot_renew`, `membership.schedule_rejected`, `membership.benefit_rejected`, `class.cannot_cancel`, `enrollment.cannot_move`, `enrollment.attendance_rejected`, `records.not_enabled`, `record_type.not_found`, `record_request.not_found`, `record_request.rejected`, `access.not_enabled`, `access_check.not_found`, `check_in.rejected`, `booking.not_found`, `order.cannot_move`, `order.changed`, `order.rejected`, `order.cannot_change`, `order.payment_rejected`, `payments.not_enabled`, `api_key.owner_missing`, `webhook.invalid_url`, `webhook_endpoint.not_found`, `webhook_endpoint.limit_reached`, `webhook_endpoint.disabled`, `webhook_delivery.not_found`, `webhook_delivery.already_delivered`, `webhook_delivery.in_progress`, `quote.not_found`, `payment.not_found`, `payment.rejected`, `booking.payment_rejected`, `enrollment.payment_rejected`, `live_charge.not_found`, `live_charge.rejected`, `refund.not_found`, `refund.rejected`, `dispute.not_found`, `membership.coupon_rejected`, `invoice.not_found`, `customer.not_found`, `customer.phone_taken`, `customer.document_taken`, `customer.identity_conflict`, `conversation.not_found`, `conversations.not_available`, `conversation.window_closed`, `conversation.held_by_other`, `conversation.send_failed`, `conversation.rejected`, `commerce.not_enabled`, `counter.not_enabled`, `cash_shift.not_found`, `option_answer.not_found`, `request.invalid`, `request.invalid_json`, `request.unsupported_media_type`, `request.too_large`, `request.invalid_cursor`, `request.not_found`, `request.method_not_allowed`, `idempotency.invalid_key`, `idempotency.key_reused`, `idempotency.in_progress`, `rate_limit.exceeded`, `server.error`.
    pub code: String,
    /// What went wrong and how to fix it, for a developer.
    pub message: String,
    /// Send this to support to have the request traced.
    pub request_id: String,
    /// Each problem with the request, for `request.invalid`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issues: Option<Vec<ErrorIssuesItem>>,
}

/// Something that changed in the workspace.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    pub id: String,
    /// Always `event`.
    pub object: String,
    /// One of `order.created`, `order.updated`, `order.overdue`, `order_intake.updated`, `product.created`, `product.updated`, `product.deleted`, `product.stock_changed`, `table_bill.opened`, `table_bill.updated`, `table_bill.closed`, `table_reservation.created`, `table_reservation.updated`, `booking.created`, `booking.updated`, `class_session.created`, `class_session.updated`, `enrollment.created`, `enrollment.updated`, `enrollment.waitlist_offered`, `membership.created`, `membership.updated`, `membership.payment_due`, `membership.payment_paid`, `membership.expired`, `membership.plan_change_requested`, `membership.renewal_requested`, `check_in.created`, `work_order.created`, `work_order.updated`, `asset.created`, `asset.updated`, `service.created`, `service.updated`, `professional.created`, `professional.updated`, `block.created`, `block.deleted`, `customer.created`, `customer.updated`, `record.completed`, `conversation.handoff_requested`, `conversation.resolved`, `message.received`, `survey.responded`, `payment.created`, `payment.paid`, `payment.failed`, `payment.expired`, `payment.canceled`, `payment.refunded`, `payment.review_required`, `payment.disputed`, `invoice.issued`, `credit_note.issued`.
    pub r#type: String,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// What the event is about as it is now, told apart by its `object`: an order, a location's order settings, a product, a booking, a service, a professional, a block, a class session, an enrollment, a membership, a check-in, a customer, a customer record, a conversation, a message, a survey response, a payment, an invoice, a work order, an asset, a table bill or a table reservation (a credit note is an invoice with `kind: credit_note`). Null when it no longer exists, except a removed block, which is sent as it was, and a deleted product, which is sent as its `id` with `deleted: true`.
    pub data: Option<Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EventList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Event>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for EventList {
    type Item = Event;

    fn into_page(self) -> (Vec<Event>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GiftCardBuyer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GiftCard {
    pub id: String,
    /// Always `gift_card`.
    pub object: String,
    pub location_id: String,
    /// What the holder types or shows when paying: send it as `discount_code` when quoting or creating an order, a booking or an enrollment. It pays up to its balance on top of the promotions, and what it does not use stays on it.
    pub code: String,
    /// `pending` waits for its payment and works once it is paid; `used` has no balance left; `expired` passed `expires_at`; `canceled` was taken back by the business. One of `pending`, `active`, `used`, `expired`, `canceled`.
    pub state: String,
    /// What it was sold for.
    pub value: Money,
    /// What is left to spend.
    pub balance: Money,
    pub recipient_name: Option<String>,
    pub message: Option<String>,
    /// Who bought it. Null when that customer was deleted.
    pub buyer: Option<GiftCardBuyer>,
    /// The sale, as payments name it.
    pub operation_reference: Option<String>,
    /// The card's page: its value, balance, code and QR, for whoever holds it.
    pub url: String,
    pub expires_at: Option<String>,
    pub activated_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GiftCardCreate {
    /// Who buys it, who pays and who gets it on WhatsApp once paid: the customer's `id`, or `ext:` followed by your `external_id`.
    pub customer_id: String,
    /// What it is worth, in the currency's minor unit.
    pub amount: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient_name: Option<String>,
    /// Shown on the card's page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Months it lasts, counted from its payment. Left out, it never expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validity_months: Option<i64>,
    /// How it is paid. A way your system already collected (`cash`, `bank_transfer`, `card`, `other`) is written down as paid and the card works at once; with `online` or `online_transfer` Wonkka sends the customer the link and the card works once it is paid. One of `cash`, `bank_transfer`, `card`, `other`, `online`, `online_transfer`.
    pub payment_method: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GiftCardList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<GiftCard>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for GiftCardList {
    type Item = GiftCard;

    fn into_page(self) -> (Vec<GiftCard>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HoursChangeProfessional {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HoursChangeHoursItem {
    /// The day of the week, from 0 (Sunday) to 6 (Saturday).
    pub day_of_week: i64,
    /// When it opens, as `HH:MM` in the location's time zone.
    pub start_time: String,
    /// When it closes, as `HH:MM` in the location's time zone.
    pub end_time: String,
}

/// A week of hours the location, or one professional, keeps from one date until another, or for good, in place of the usual week (summer hours). On a date two of the same owner cover, the one that starts last holds. On the dates of one of the location's, professionals and units work only what it leaves open of their own hours.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HoursChange {
    pub id: String,
    /// Always `hours_change`.
    pub object: String,
    pub location_id: String,
    /// Whose hours it changes: the location's or one professional's. One of `location`, `professional`.
    pub scope: String,
    pub professional: Option<HoursChangeProfessional>,
    /// The first day it holds, as `YYYY-MM-DD` in the location's time zone.
    pub starts_on: String,
    pub ends_on: Option<String>,
    pub name: Option<String>,
    /// The week it keeps on those days, in place of the usual one. A day of the week with no stretch is closed.
    pub hours: Vec<HoursChangeHoursItem>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HoursChangeCreateHoursItem {
    /// The day of the week, from 0 (Sunday) to 6 (Saturday).
    pub day_of_week: i64,
    /// When it opens, as `HH:MM` in the location's time zone.
    pub start_time: String,
    /// When it closes, as `HH:MM` in the location's time zone.
    pub end_time: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HoursChangeCreate {
    /// This professional's hours, kept inside the location's usual week. Left out, the location's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub professional_id: Option<String>,
    /// The first day it holds, as `YYYY-MM-DD`: today or later, in the location's time zone.
    pub starts_on: String,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub ends_on: Option<Option<String>>,
    /// A name for the team.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The week it keeps on those days: at least one stretch, none overlapping another of its day. A day left out is closed.
    pub hours: Vec<HoursChangeCreateHoursItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HoursChangeDeleted {
    pub id: String,
    /// Always `hours_change`.
    pub object: String,
    pub deleted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HoursChangeList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<HoursChange>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for HoursChangeList {
    type Item = HoursChange;

    fn into_page(self) -> (Vec<HoursChange>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// An electronic invoice or credit note the business issued for a payment.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Invoice {
    pub id: String,
    /// Always `invoice`.
    pub object: String,
    pub location_id: String,
    /// An `invoice` for a payment, or a `credit_note` that takes back an invoice or part of it. One of `invoice`, `credit_note`.
    pub kind: String,
    /// The voucher's letter, as the tax agency classes it.
    pub letter: Option<String>,
    /// The sales point and the number, as the voucher prints.
    pub number: Option<String>,
    /// The authorization code the tax agency gave it.
    pub cae: Option<String>,
    /// The day the authorization code expires.
    pub cae_expires_on: Option<String>,
    /// The day the voucher is dated.
    pub issued_on: Option<String>,
    pub amount: Money,
    /// The payment it invoices.
    pub payment_id: Option<String>,
    pub customer_id: Option<String>,
    /// For a credit note, the invoice it takes back.
    pub credits_invoice_id: Option<String>,
    /// Whether it was issued in the tax agency's test environment, with no fiscal value.
    pub test: bool,
    /// The voucher's public page, as the customer opens it.
    pub url: String,
    /// The voucher as a PDF. Anyone with the link can open it.
    pub pdf_url: String,
    /// When the tax agency authorized it.
    pub issued_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InvoiceList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Invoice>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for InvoiceList {
    type Item = Invoice;

    fn into_page(self) -> (Vec<Invoice>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiveChargePays {
    /// One of `order`, `booking`, `enrollment`, `membership`, `work_order`, `table_reservation`.
    pub r#type: String,
    pub id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiveChargeInstrument {
    /// `qr`: show `qr_payload` as a QR; `link`: a page to open, or to show as a QR; `cvu`: the business's CVU at Cresium. One of `qr`, `link`, `cvu`.
    pub kind: String,
    /// What the QR encodes, for `qr`.
    pub qr_payload: Option<String>,
    /// The page, for `link`.
    pub url: Option<String>,
    /// The CVU, for `cvu`.
    pub account: Option<String>,
    /// The CVU's alias.
    pub alias: Option<String>,
    /// Who the account belongs to: the business.
    pub holder: Option<String>,
}

/// Money the team asks for in front of the buyer, which a provider collects while they wait: a QR, a CVU or a card link.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiveCharge {
    /// The charge's payment: the same `id` reads it in `GET /payments/{id}`.
    pub id: String,
    /// Always `live_charge`.
    pub object: String,
    pub location_id: String,
    /// `waiting` for the buyer to pay; `confirming`: the provider took the money and is confirming it; `paid`; `failed`, `expired` and `canceled` collected nothing; `review` waits for the team (a second payment, an answer that was lost). One of `waiting`, `confirming`, `paid`, `failed`, `expired`, `canceled`, `review`.
    pub status: String,
    /// One of `qr`, `cvu`, `card`.
    pub way: String,
    pub amount: Money,
    /// What it charges for.
    pub pays: Option<LiveChargePays>,
    /// When the provider stops offering it. Null where it has no window.
    pub expires_at: Option<String>,
    /// What the buyer pays with. Only the answer that starts the charge carries it (and its replay with the same `Idempotency-Key`): keep it to show it. Null when reading the charge again.
    pub instrument: Option<LiveChargeInstrument>,
}

/// What to charge now, when it is a part of what is owed. Left out, everything it still owes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiveChargeCreateAmount {
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiveChargeCreate {
    /// The order: its `id`, or `ext:` followed by your `external_id` to ask payment for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<String>,
    /// The booking: its `id`, or `ext:` followed by your `external_id` to ask payment for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub booking_id: Option<String>,
    /// The enrollment, by its `id` to ask payment for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enrollment_id: Option<String>,
    /// The work order, by its `id` to ask payment for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_order_id: Option<String>,
    /// The membership whose waiting fee to charge, by its `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_id: Option<String>,
    /// How the buyer pays: `qr`, a Mercado Pago QR for the exact amount, which any wallet scans; `cvu`, a transfer to the business's CVU at Cresium; `card`, a Mercado Pago checkout the buyer opens. Only the ways the location has connected are taken. One of `qr`, `cvu`, `card`.
    pub way: String,
    /// What to charge now, when it is a part of what is owed. Left out, everything it still owes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<LiveChargeCreateAmount>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocationCoordinates {
    pub latitude: f64,
    pub longitude: f64,
}

/// A place the business sells or works from.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Location {
    pub id: String,
    /// Always `location`.
    pub object: String,
    pub name: String,
    pub address: Option<String>,
    /// IANA time zone of the location.
    pub timezone: String,
    /// Where the location is on the map. Null when the business did not pick its address from the map.
    pub coordinates: Option<LocationCoordinates>,
    /// The ways a customer can pay ahead here, as a write takes them in `payment_method`. `online` is a Mercado Pago checkout, `online_transfer` a bank transfer Wonkka confirms by itself, `bank_transfer` a transfer the team confirms, and `cash` an order paid when it is picked up or delivered. Empty when nothing is paid ahead. One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    pub payment_methods: Vec<String>,
    /// How long a customer has to pay ahead for a booking, a class or an order before what was held for them is freed. Null when the location does not collect payments.
    pub payment_window_minutes: Option<i64>,
    /// What the location has switched on that the owner's plan includes. An endpoint of a module that is off here answers with its `*.not_enabled` error. One of `reservations`, `rentals`, `classes`, `memberships`, `access`, `commerce`, `counter`, `dining`, `work_orders`, `records`, `payments`, `staff`, `resources`, `analytics`, `advanced_catalog`, `satisfaction_surveys`, `automatic_printing`, `electronic_invoicing`.
    pub modules: Vec<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocationList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Location>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for LocationList {
    type Item = Location;

    fn into_page(self) -> (Vec<Location>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// What a full card gives, as a personal code.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LoyaltyProgramReward {
    /// `free_item` gives `units` of what it covers free; `percentage` and `fixed` take a share or an amount off. One of `free_item`, `percentage`, `fixed`.
    pub r#type: String,
    pub units: Option<i64>,
    pub percent: Option<f64>,
    pub amount: Option<Money>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LoyaltyProgram {
    pub id: String,
    /// Always `loyalty_program`.
    pub object: String,
    pub location_id: String,
    pub name: String,
    /// `paused` keeps the rewards already earned but counts no new visits. Archived cards are not listed. One of `active`, `paused`.
    pub status: String,
    /// Visits that fill the card and earn its reward.
    pub stamps_required: i64,
    /// What a full card gives, as a personal code.
    pub reward: LoyaltyProgramReward,
    pub customers_with_stamps: i64,
    /// Rewards earned and not used yet.
    pub rewards_available: i64,
    pub rewards_redeemed: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LoyaltyProgramList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<LoyaltyProgram>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for LoyaltyProgramList {
    type Item = LoyaltyProgram;

    fn into_page(self) -> (Vec<LoyaltyProgram>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipPlan {
    pub id: String,
    pub name: String,
}

/// How often the plan is paid: every `count` `unit`s.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipInterval {
    /// One of `day`, `week`, `month`, `year`.
    pub unit: String,
    pub count: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipAutomaticDebit {
    /// `active`: Mercado Pago charges every period by itself. `retrying`: the period's charge was refused and Mercado Pago tries again. `failed`: it ran out of tries, so that period went out as a payment link; the next one is charged as usual. One of `active`, `retrying`, `failed`.
    pub status: String,
    /// When Mercado Pago charges next.
    pub next_charge_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipFixedSlotsItemService {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipFixedSlotsItem {
    /// The weekly schedule, from `GET /class-schedules`.
    pub schedule_id: String,
    /// From 0 (Sunday) to 6 (Saturday).
    pub weekday: i64,
    pub start_time: String,
    pub service: MembershipFixedSlotsItemService,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipMakeupsItemService {
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipMakeupsItem {
    /// The class they missed: one they skipped, or one the business closed or cancelled. Send it as `makeup_of_class_session_id` when enrolling them in another.
    pub class_session_id: String,
    pub service: MembershipMakeupsItemService,
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// They have to take another class before then.
    pub makeup_until: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipBenefitsItem {
    pub name: String,
    /// One of `service`, `access`.
    pub kind: String,
    pub service_id: Option<String>,
    /// Uses given for the stretch. Null is unlimited.
    pub granted: Option<i64>,
    pub used: i64,
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
}

/// A customer's membership: the plan they pay and how it stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Membership {
    pub id: String,
    /// Always `membership`.
    pub object: String,
    pub location_id: String,
    /// `active` has its fee paid or, once `current_period_end` passed, is still inside the plan's days to pay (`standing` reads `owing`); `past_due` owes a fee: its days to pay ran out, or the member joined with a first fee still to pay online; `paused` is on hold; `canceled` and `expired` ended. Only an `active` membership whose paid period has not ended opens the door: the days to pay are for paying, and let nobody in. One of `active`, `past_due`, `paused`, `canceled`, `expired`.
    pub status: String,
    pub customer: MembershipCustomer,
    /// The plan the member is on. Null when it was deleted.
    pub plan: Option<MembershipPlan>,
    /// `pack` is a pack bought once: it never renews, is not paused and ends when it expires or its benefits run out. A customer may hold several. One of `recurring`, `pack`.
    pub r#type: String,
    /// What the member pays each period.
    pub price: Money,
    /// How often the plan is paid: every `count` `unit`s.
    pub interval: MembershipInterval,
    /// A moment in UTC, in ISO 8601.
    pub current_period_start: String,
    /// Until when what was paid lasts.
    pub current_period_end: String,
    /// Where the member stands with their fee, as the panel shows it. `current`: paid, more than a week left. `expiring`: paid, ends within a week. `owing`: the period ended and its fee can still be paid on time. `expired`: past the days to pay. `pending`: joined with a first fee still to pay online. `inactive`: paused or ended. One of `current`, `expiring`, `owing`, `expired`, `pending`, `inactive`.
    pub standing: String,
    /// The end of the last day the next fee can be paid on time: `current_period_end` plus the plan's days to pay.
    pub pay_until: String,
    /// The fee the member owes right now, without the late fee: a fee waiting to be paid, or the period after the one that ended. Zero when nothing is owed.
    pub amount_due: Money,
    /// What paying `amount_due` today adds for being late, by the plan's `late_fees`. Zero when it is on time.
    pub late_fee: Money,
    /// Where the customer pays the fee online, while a payment link is open. Null otherwise.
    pub payment_url: Option<String>,
    /// The day of the month the plan is paid on. Null when the member pays on the day they joined.
    pub billing_day: Option<i64>,
    /// The member's latest check-in at the location. Null when they never came in.
    pub last_visit_at: Option<String>,
    /// The member's automatic debit, when the business's Mercado Pago charges them every period. Null when they pay each fee from a reminder or by hand. A fee registered another way (`POST /memberships/{id}/renew`, or the team at the desk) ends the automatic debit too.
    pub automatic_debit: Option<MembershipAutomaticDebit>,
    /// The class days and times the member keeps every week. Each paid period seats them in those classes, covered by the plan.
    pub fixed_slots: Vec<MembershipFixedSlotsItem>,
    /// Classes of their fixed schedule the member missed and can still make up: the ones they skipped, and the ones the business closed or cancelled.
    pub makeups: Vec<MembershipMakeupsItem>,
    /// What the plan gives the member right now and how much of it was used: one entry per benefit, for the period or the week that is running.
    pub benefits: Vec<MembershipBenefitsItem>,
    /// Since when it is on hold. While the status is still `active`, a pause booked for that moment: the end of the paid period, on a plan that pauses that way. Null when there is no pause.
    pub paused_at: Option<String>,
    /// Why it was paused, in the words of whoever paused it. Null when none was given, and when there is no pause.
    pub pause_reason: Option<String>,
    /// The day the member plans to be back, as `YYYY-MM-DD` in the location's time zone: Wonkka resumes the membership that day. When that day finds no paid time left to come back to, the membership stays paused and this goes back to null: renew it instead. Null when the pause has no end set.
    pub resumes_on: Option<String>,
    pub canceled_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipBenefitAdjust {
    /// Which benefit of the plan: one that covers a `service`, or its visits (`access`). One of `service`, `access`.
    pub kind: String,
    /// With `service`, the service the benefit covers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_id: Option<String>,
    /// How many uses the member had in the week or period that is running, what Wonkka booked included. It cannot go under what Wonkka booked nor over what the plan gives.
    pub used: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCancel {
    /// Why it ends. Kept with the cancellation; the team reads it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCouponDiscount {
    /// One of `percentage`, `fixed_amount`.
    pub kind: String,
    /// For `percentage`.
    pub percentage: Option<f64>,
    /// For `fixed_amount`, in the business's currency. Null when it has no amount in it.
    pub amount_off: Option<Money>,
}

/// A coupon the business created for its members' renewal fees. Not an order's discount code.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCoupon {
    pub id: String,
    /// Always `membership_coupon`.
    pub object: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub discount: MembershipCouponDiscount,
    /// How many charges it discounts. Null for every one.
    pub cycles: Option<i64>,
    /// The last day it can be used, as `YYYY-MM-DD`.
    pub expires_on: Option<String>,
    pub max_uses: Option<i64>,
    pub uses: i64,
    /// One of `active`, `expired`, `used_up`, `archived`.
    pub status: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCouponList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<MembershipCoupon>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for MembershipCouponList {
    type Item = MembershipCoupon;

    fn into_page(self) -> (Vec<MembershipCoupon>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCouponPreviewDiscount {
    /// One of `percentage`, `fixed_amount`.
    pub kind: String,
    /// For `percentage`.
    pub percentage: Option<f64>,
    /// For `fixed_amount`, in the business's currency. Null when it has no amount in it.
    pub amount_off: Option<Money>,
}

/// What a coupon would do to a member's coming charges.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCouponPreview {
    /// Always `membership_coupon_preview`.
    pub object: String,
    pub code: String,
    pub name: String,
    pub discount: MembershipCouponPreviewDiscount,
    pub cycles: Option<i64>,
    /// Each charge before the coupon.
    pub fee: Money,
    /// Each charge with it.
    pub discounted_fee: Money,
    /// The first charge it would discount.
    pub starts_at: Option<String>,
    /// The last one. Null when it lasts forever.
    pub ends_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCouponPreviewRequest {
    /// The coupon's code, as the business created it in Cobros. Case and spaces do not matter.
    pub code: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCouponSet {
    /// The coupon's code, as the business created it in Cobros. Null takes the coupon off.
    pub code: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCouponStateCoupon {
    pub code: String,
    /// One of `percentage`, `fixed_amount`.
    pub kind: String,
    /// For `percentage`.
    pub percentage: Option<f64>,
    /// For `fixed_amount`, in the business's currency. Null when it has no amount in it.
    pub amount_off: Option<Money>,
    pub cycles_total: Option<i64>,
    pub cycles_remaining: Option<i64>,
}

/// The coupon on a membership.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCouponState {
    /// Always `membership_coupon_state`.
    pub object: String,
    pub membership_id: String,
    /// Whether the membership can take a coupon: one that ended cannot.
    pub available: bool,
    /// The fee before the coupon.
    pub fee: Option<Money>,
    /// When the next fee is due: the first a new coupon discounts.
    pub next_charge_at: Option<String>,
    /// The last fee the coupon discounts. Null while it lasts forever, and without a coupon.
    pub ends_at: Option<String>,
    /// The coupon on it. Null when it has none.
    pub coupon: Option<MembershipCouponStateCoupon>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCreateScheduleItem {
    /// The weekly schedule, from `GET /class-schedules`.
    pub schedule_id: String,
    /// One of the schedule's days, from 0 (Sunday) to 6 (Saturday).
    pub weekday: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipCreate {
    /// Who becomes a member: the customer's `id`, or `ext:` followed by your `external_id`. Create the customer first with `PUT /customers/{id}`.
    pub customer_id: String,
    /// The plan, from `GET /membership-plans`.
    pub plan_id: String,
    /// How the first period is paid. `cash`, `bank_transfer`, `card` and `other`: your system already collected it, and Wonkka writes the payment down and starts the membership as `active`. `online`: Wonkka sends the customer a payment link on WhatsApp, and the membership is `past_due` until they pay. `online_transfer` does the same with a transfer to the business's account at Cresium, which Wonkka confirms by itself. Where the location collects online with Mercado Pago and the plan renews by months or years, paying that first fee also starts the automatic debit: Mercado Pago charges each following period by itself. One of `cash`, `bank_transfer`, `card`, `other`, `online`, `online_transfer`.
    pub payment_method: String,
    /// The first day of the period paid, as `YYYY-MM-DD` in the location's time zone. Left out, today. The period lasts one interval of the plan, or runs to the plan's billing day when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_on: Option<String>,
    /// The customer's document number, for a plan that asks for one (`requires_document`). Saved to the customer only when their profile has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    /// For a member who already pays the business, brought over from another system: the last day they paid for, as `YYYY-MM-DD` in the location's time zone. The membership starts `active` through that day, no payment is written down and the customer gets no message; renewals run from there. Not with `payment_method: online` or `online_transfer`, and `starts_on` is not read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_end: Option<String>,
    /// The class days and times the member keeps, saved with the fee so they are seated at once. A time that filled up meanwhile leaves the schedule unsaved and the membership in: read `fixed_slots` and set it again with `PUT /memberships/{id}/schedule`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Vec<MembershipCreateScheduleItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Membership>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for MembershipList {
    type Item = Membership;

    fn into_page(self) -> (Vec<Membership>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipPause {
    /// Why it is paused. Kept with the pause; the team reads it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The day the member plans to be back, as `YYYY-MM-DD` in the location's time zone, after today. Wonkka resumes the membership that day. Left out, it stays paused until it is resumed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resumes_on: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipPlanList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<MembershipPlan>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for MembershipPlanList {
    type Item = MembershipPlan;

    fn into_page(self) -> (Vec<MembershipPlan>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipRenew {
    /// How the fee is paid. `cash`, `bank_transfer`, `card` and `other`: your system already collected it, and Wonkka writes the payment down and extends the membership. `online`: Wonkka sends the customer a payment link on WhatsApp, and the period is extended when they pay. `online_transfer` does the same with a transfer to the business's account at Cresium, which Wonkka confirms by itself. A membership on automatic debit is charged by Mercado Pago each period: renewing it here ends that debit, and an `online` fee paid on Mercado Pago starts a new one. One of `cash`, `bank_transfer`, `card`, `other`, `online`, `online_transfer`.
    pub payment_method: String,
    /// Whether this fee is let off the plan's late fee. Left out, a fee paid late adds it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waive_late_fee: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipScheduleSlotsItem {
    /// The weekly schedule, from `GET /class-schedules`.
    pub schedule_id: String,
    /// One of the schedule's days, from 0 (Sunday) to 6 (Saturday).
    pub weekday: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MembershipSchedule {
    /// Every day and time the member keeps after this request. Empty drops them all.
    pub slots: Vec<MembershipScheduleSlotsItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MessageMedia {
    /// One of `audio`, `document`, `image`, `video`.
    pub kind: String,
    pub mime_type: Option<String>,
    pub filename: Option<String>,
    /// The link the panel opens the file with. It answers a member of the team signed in to Wonkka, not an API key.
    pub url: String,
}

/// One WhatsApp message of a conversation.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Message {
    pub id: String,
    /// Always `message`.
    pub object: String,
    pub conversation_id: String,
    /// `inbound` came from the customer, `outbound` went to them. One of `inbound`, `outbound`.
    pub direction: String,
    /// Who wrote it. One of `customer`, `assistant`, `team`.
    pub sender: String,
    /// The person of the team who wrote it, when one did from the panel.
    pub author: Option<String>,
    /// WhatsApp's kind of message: `text`, `image`, `audio`, `video`, `document`, `interactive`, `template`, `reaction` and others.
    pub r#type: String,
    /// What it says, as the panel shows it: the text, a media file's caption, a reaction's emoji. Empty for media sent alone.
    pub text: String,
    /// The file it carries. Null for a text.
    pub media: Option<MessageMedia>,
    /// How far it got, as WhatsApp reports it: `received` for an inbound one; `accepted`, `sent`, `delivered`, `read` or `failed` for an outbound one.
    pub status: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MessageList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Message>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for MessageList {
    type Item = Message;

    fn into_page(self) -> (Vec<Message>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MessageSend {
    /// What to tell the customer, as plain text.
    pub text: String,
}

/// An amount of money.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Money {
    /// The amount in the currency's minor unit, as an integer: 140000 is 1,400.00.
    pub amount: i64,
    /// ISO 4217 currency code.
    pub currency: String,
}

/// Whether an answer of a product option can be ordered now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionAnswerAvailability {
    pub id: String,
    /// Always `option_answer`.
    pub object: String,
    /// The option the answer belongs to.
    pub option_id: String,
    pub label: String,
    pub available: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionAnswerAvailabilityList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<OptionAnswerAvailability>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for OptionAnswerAvailabilityList {
    type Item = OptionAnswerAvailability;

    fn into_page(self) -> (Vec<OptionAnswerAvailability>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionAnswerAvailabilityRequestAnswersItem {
    /// The answer's `id`, as the product's `options` list it.
    pub id: String,
    /// `false` marks it sold out: no order takes it, on WhatsApp, in the panel or here, until it is `true` again.
    pub available: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionAnswerAvailabilityRequest {
    pub answers: Vec<OptionAnswerAvailabilityRequestAnswersItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderFulfillmentCoordinates {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderFulfillmentDeliveryWindow {
    /// The delivery slot it was placed in.
    pub slot_id: String,
    pub name: String,
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// A moment in UTC, in ISO 8601.
    pub ends_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderFulfillment {
    /// How it reaches the customer; `dine_in` is eaten at a table of the location. One of `pickup`, `delivery`, `shipping`, `dine_in`.
    pub mode: String,
    /// Where the order is on its way to the customer. One of `pending`, `accepted`, `preparing`, `ready`, `delivering`, `delivered`, `canceled`.
    pub status: String,
    /// When the customer asked for it; null is as soon as possible.
    pub scheduled_for: Option<String>,
    pub address: Option<String>,
    /// Where it goes on the map, when the customer shared their location on WhatsApp. Null when only an address was written.
    pub coordinates: Option<OrderFulfillmentCoordinates>,
    /// Floor, apartment and what the courier needs to know.
    pub notes: Option<String>,
    /// The window the delivery goes in, for a business that delivers at set times. Null for any other order.
    pub delivery_window: Option<OrderFulfillmentDeliveryWindow>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderItemsItemAnswersItem {
    /// The answer of the product's option. Null when the business deleted it since.
    pub answer_id: Option<String>,
    /// What was asked, as it read when the order was placed.
    pub question: String,
    /// What was answered, as it read then.
    pub answer: String,
    /// How many units of the line took it.
    pub quantity: i64,
    /// What it added to each unit, already inside `unit_price`.
    pub surcharge: Money,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderItemsItemComponentsItem {
    pub product_id: String,
    pub external_id: Option<String>,
    pub name: String,
    /// Units the whole line delivers of it.
    pub quantity: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderItemsItem {
    pub id: String,
    pub product_id: Option<String>,
    /// Your code for the product, as it is now.
    pub external_id: Option<String>,
    /// The item whose answer added this product to the order. Null for a product the customer ordered.
    pub parent_item_id: Option<String>,
    /// The product's name when the order was placed.
    pub name: String,
    pub quantity: i64,
    /// What a unit costs for the way the order is paid, before any discount.
    pub list_unit_price: Money,
    pub unit_price: Money,
    /// What a promotion or the discount code took off the line. `total` already has it taken off.
    pub discount: Money,
    pub total: Money,
    pub notes: Option<String>,
    /// What the line answered to the product's options. A product an answer added is an item of its own.
    pub answers: Vec<OrderItemsItemAnswersItem>,
    /// What a bundle delivers: the products inside it, which carry no price of their own. Empty for any other product.
    pub components: Vec<OrderItemsItemComponentsItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderPromotionsItem {
    pub id: Option<String>,
    /// As the promotion read when the order was priced.
    pub name: String,
    /// What it took off the order.
    pub amount: Money,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderDiningTable {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderDining {
    /// The table it is taken to. Null until they sit down, and on a bill at no table.
    pub table: Option<OrderDiningTable>,
    /// The table bill it is on. Null until they sit down.
    pub bill_id: Option<String>,
    /// The table reservation it was ordered ahead for.
    pub reservation_id: Option<String>,
}

/// Products a customer ordered.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Order {
    pub id: String,
    /// Always `order`.
    pub object: String,
    /// The order's number, as the business and the customer read it.
    pub reference: String,
    /// Your own id for it, when your system created it through the API.
    pub external_id: Option<String>,
    pub location_id: String,
    /// `pending_payment` waits for the customer to pay; `confirmed` is an order to prepare; `completed` was delivered; `canceled` and `expired` will not happen. One of `pending_payment`, `confirmed`, `completed`, `canceled`, `expired`.
    pub status: String,
    pub fulfillment: OrderFulfillment,
    pub customer: Option<OrderCustomer>,
    pub items: Vec<OrderItemsItem>,
    pub subtotal: Money,
    pub discount: Money,
    /// The discount code the order was priced with. Null when none was used, or when promotions saved more: they never add up.
    pub discount_code: Option<String>,
    /// The promotions behind `discount`. Empty when a code or nothing applied.
    pub promotions: Vec<OrderPromotionsItem>,
    pub delivery_fee: Money,
    pub total: Money,
    /// What the business collected and still keeps, online or by hand: everything collected less `refunded`.
    pub paid: Money,
    /// What was given back to the customer, of what they had paid.
    pub refunded: Money,
    /// What is still owed: `total` less everything collected, which is `paid` plus `refunded`, and never below 0. A refund does not reopen the debt: paid in full and then refunded in full, it reads `paid` 0, `refunded` the total and `balance` 0.
    pub balance: Money,
    /// How the customer chose to pay. `cash` is paid when the order is picked up or delivered. One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    pub payment_method: Option<String>,
    pub notes: Option<String>,
    /// Where the order came from: WhatsApp, the panel (`dashboard`), the in-store counter, an import, this API or Wonkka itself. One of `whatsapp`, `dashboard`, `counter`, `import`, `api`, `system`.
    pub source: String,
    /// Where it is eaten, for a `dine_in` order. Null for any other.
    pub dining: Option<OrderDining>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
    pub confirmed_at: Option<String>,
    /// When the business took the order to prepare it.
    pub accepted_at: Option<String>,
    /// When it was ready to be picked up or sent.
    pub ready_at: Option<String>,
    /// When it was handed to the customer.
    pub delivered_at: Option<String>,
    pub canceled_at: Option<String>,
    /// Why the business cancelled it, as the customer was told. Null for an order that is not cancelled, or that the customer cancelled.
    pub cancellation_reason: Option<String>,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderCancel {
    /// Why it was cancelled. The customer is told this reason.
    pub reason: String,
    /// Whether the customer is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

/// What a change did to an order and to what it owes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderChange {
    /// Always `order_change`.
    pub object: String,
    /// `false` when the request left the order as it was: nothing was written and nobody was told.
    pub changed: bool,
    /// Whether its lines or its delivery fee were priced again. A new address or new notes alone change no price.
    pub repriced: bool,
    /// What the order added up to before the change.
    pub previous_total: Money,
    pub total: Money,
    /// What was already collected for the order.
    pub paid: Money,
    /// What is still owed after the change. A higher total leaves more owed; nothing is charged by this call.
    pub outstanding: Money,
    /// What was collected over the new total. It is not refunded by this call: the team decides and refunds it from the panel.
    pub overpaid: Money,
    /// What the change did to the order's payment request. `none`: no request was payable. `unchanged`: one is, and the total did not move. `replaced`: the request for the previous total was called off (its link no longer works) and the order was asked for again for the new total; the customer is sent the new link. `failed`: the previous request was called off and the change was saved, but the new link could not be created, so the order has no payment request: ask for it again or record the payment. One of `none`, `unchanged`, `replaced`, `failed`.
    pub payment_request: String,
    /// Where the customer pays the new request, when `payment_request` is `replaced` and it was asked for online. Null otherwise.
    pub checkout_url: Option<String>,
    /// Whether the customer was told of the change on WhatsApp: a message with what the order has now, its total and, when it moved, where it goes. `false` when nothing changed, when `notify_customer` was `false`, when the business turned that message off, when the customer has no WhatsApp the business can write to or asked not to be written to, or when their last message to the business is more than 24 hours old.
    pub customer_notified: bool,
    pub order: Order,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderCreateItemsItemAnswersItem {
    /// The `id` of an answer of one of the product's `options`.
    pub answer_id: String,
    /// How many units of the line take it. Left out, all of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderCreateItemsItem {
    /// The product's `id`, or `ext:` followed by your `external_id`.
    pub product_id: String,
    pub quantity: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// The answers to the product's `options`. An option left unanswered takes its default; a required one without a default must be answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers: Option<Vec<OrderCreateItemsItemAnswersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderCreateFulfillment {
    /// How it reaches the customer. Left out, the way the business uses by default. One of `pickup`, `delivery`, `shipping`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Where it goes; required for a delivery or a shipment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Floor, apartment and what the courier needs to know.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// When the customer wants it, in UTC. Left out, as soon as possible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_for: Option<String>,
    /// The delivery zone the address is in, from `GET /delivery-options`. It can set the delivery fee. Only for a delivery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_zone_id: Option<String>,
    /// The delivery slot the customer picked, from `GET /delivery-options`. Required for a delivery when the business delivers at set times; it takes the place of `scheduled_for`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_slot_id: Option<String>,
    /// The day the slot is taken on, as `YYYY-MM-DD` in the location's time zone. Left out, today when the business only takes orders for the same day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_date: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderCreate {
    /// Your own id for the order. Sending the same one again creates nothing new and answers with the order already placed, so a retry is safe. An id another kind of record holds, or a record outside the key's location, is refused with `request.invalid` on `external_id`; so is the same id sent for a different customer by a key without `orders:read`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Who orders: the customer's `id`, or `ext:` followed by your `external_id`. Create the customer first with `PUT /customers/{id}`.
    pub customer_id: String,
    pub items: Vec<OrderCreateItemsItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillment: Option<OrderCreateFulfillment>,
    /// How the customer will pay, among the ways the business takes. Left out, the only way it takes; with several, one is required. One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Whether the customer is told on WhatsApp that the order was received. Left out, they are. An order that has to be paid ahead asks for its payment either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
    /// For a point of sale the team operates: `true` takes the order as the team would at the counter, even while intake is paused or under the minimum. Left out, `false`: the order is the customer's own, and those two rules refuse it with `order.rejected`. Every other rule (prices, stock, opening hours, what is paid ahead) applies either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_rules: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderDelay {
    /// How much later than it was promised.
    pub minutes: i64,
    /// Why it runs late. The customer is told this reason.
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Order>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for OrderList {
    type Item = Order;

    fn into_page(self) -> (Vec<Order>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// What was collected. Left out, it is everything the order still owes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderPaymentAmount {
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderPayment {
    /// How the customer paid. One of `cash`, `bank_transfer`, `card`, `other`.
    pub method: String,
    /// What was collected. Left out, it is everything the order still owes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<OrderPaymentAmount>,
    /// Your id for the payment. Sending the same one again records nothing new, so a retry is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether the customer gets the receipt on WhatsApp. Left out, the business's own rule decides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderProgress {
    /// The step the order reached. Orders only move forward; `delivering` is for deliveries alone, and `pending` is only where an `undo` goes back to. One of `pending`, `accepted`, `preparing`, `ready`, `delivering`, `delivered`.
    pub status: String,
    /// `true` takes back the last move made by mistake: `status` is then the step the order was at before it. It only works for a moment, until the customer is told about the move, and tells them nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undo: Option<bool>,
    /// Whether the customer is told on WhatsApp. Left out, they are. A move made without telling them cannot be taken back with `undo`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderQuoteFulfillment {
    /// One of `pickup`, `delivery`, `shipping`, `dine_in`.
    pub mode: String,
    /// When the order would be for; null is as soon as possible.
    pub scheduled_for: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderQuoteItemsItem {
    pub product_id: String,
    pub name: String,
    pub quantity: i64,
    /// What a unit costs for the way the order is paid, before any discount.
    pub list_unit_price: Money,
    pub unit_price: Money,
    /// What a promotion or the discount code takes off the line.
    pub discount: Money,
    pub total: Money,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderQuotePromotionsItem {
    pub id: Option<String>,
    pub name: String,
    pub amount: Money,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderQuoteBlockedByItem {
    /// `intake_paused`: the business is not taking orders now. `below_minimum`: what goes to an address adds up to less than the minimum. `off_menu`: something in it is only sold at other hours (`menu_hours` in the order settings). One of `intake_paused`, `below_minimum`, `off_menu`.
    pub reason: String,
    /// The reason as `order.rejected` would say it, in the workspace's language.
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderQuoteDelivery {
    /// Whether the order reached free delivery.
    pub free: bool,
    /// From what amount of products it is free; null: never.
    pub free_from: Option<Money>,
    /// What is still missing to reach free delivery.
    pub missing_for_free: Money,
    /// What the products must add up to; null: no minimum.
    pub minimum: Option<Money>,
    /// What is missing to that minimum; 0 when reached. Above 0 the order is not taken, by the assistant or by `POST /orders`, unless it is sent with `override_rules`.
    pub short_of_minimum: Money,
}

/// What an order would cost, without placing it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderQuote {
    /// Always `order_quote`.
    pub object: String,
    pub location_id: String,
    pub fulfillment: OrderQuoteFulfillment,
    /// The lines the order would have. A product an answer adds is a line of its own, and a line whose units answer differently is split.
    pub items: Vec<OrderQuoteItemsItem>,
    pub subtotal: Money,
    pub discount: Money,
    /// The discount code it is priced with, when it applies.
    pub discount_code: Option<String>,
    /// A valid code that was sent and not used, because the promotions save the customer more.
    pub discount_code_set_aside: Option<String>,
    pub promotions: Vec<OrderQuotePromotionsItem>,
    pub delivery_fee: Money,
    pub total: Money,
    /// The way of paying it is priced for. One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    pub payment_method: Option<String>,
    /// Whether the order has to be paid before it is prepared: it would be created as `pending_payment`.
    pub payment_required: bool,
    /// Why `POST /orders` would refuse this order as it was sent, though it has a price. Empty when it would be taken, and always empty when it was sent with `override_rules`.
    pub blocked_by: Vec<OrderQuoteBlockedByItem>,
    /// The delivery's terms, for an order that goes to an address. Null for a pickup.
    pub delivery: Option<OrderQuoteDelivery>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderReschedule {
    /// The new moment the customer gets it, in UTC, inside the location's opening hours.
    pub scheduled_for: String,
    /// Whether the customer is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderSettingsMenuHoursItemHours {
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderSettingsMenuHoursItem {
    pub name: String,
    /// The days it runs on in the location's week, 0 being Sunday.
    pub weekdays: Vec<i64>,
    pub hours: OrderSettingsMenuHoursItemHours,
    pub product_ids: Vec<String>,
    pub category_ids: Vec<String>,
}

/// Whether orders are being taken right now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderSettingsIntake {
    /// Whether the business stopped taking orders for now. Meanwhile the assistant takes none and `POST /orders` answers `order.rejected`, unless the order is sent with `override_rules`.
    pub paused: bool,
    /// When the pause lifts by itself; null while not paused, or until someone resumes it.
    pub paused_until: Option<String>,
}

/// How a location takes orders.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderSettings {
    /// Always `order_settings`.
    pub object: String,
    pub location_id: String,
    /// The ways an order reaches the customer here. One of `pickup`, `delivery`, `shipping`.
    pub fulfillment_modes: Vec<String>,
    /// The one an order takes when it names none. One of `pickup`, `delivery`, `shipping`.
    pub default_fulfillment_mode: String,
    /// Whether orders are only taken for today; otherwise they can be scheduled for a later day.
    pub same_day_only: bool,
    /// What a delivery costs where a zone or a slot does not say otherwise.
    pub delivery_fee: Money,
    /// What a delivery's products must add up to; null is no minimum. A zone may set its own.
    pub minimum_order: Option<Money>,
    /// From what amount of products the delivery is free; null is never.
    pub free_delivery_from: Option<Money>,
    /// The ways an order can be paid here. `cash` is paid when it is picked up or delivered, never for a shipment. One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    pub payment_methods: Vec<String>,
    /// Parts of the catalog only sold at some hours, on the location's clock. A product in several is sold during each; one in none, at any time.
    pub menu_hours: Vec<OrderSettingsMenuHoursItem>,
    /// Whether orders are being taken right now.
    pub intake: OrderSettingsIntake,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderUpdateItemsItemAnswersItem {
    /// The `id` of an answer of one of the product's `options`.
    pub answer_id: String,
    /// How many units of the line take it. Left out, all of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderUpdateItemsItem {
    /// The product's `id`, or `ext:` followed by your `external_id`.
    pub product_id: String,
    pub quantity: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// The answers to the product's `options`. An option left unanswered takes its default; a required one without a default must be answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers: Option<Vec<OrderUpdateItemsItemAnswersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderUpdateFulfillment {
    /// Where it goes now, for a delivery or a shipment. On its own it changes no price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Floor, apartment and what the courier needs to know, for a delivery. `null` or an empty text clears them.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub notes: Option<Option<String>>,
    /// The delivery zone it goes to now, from `GET /delivery-options`: the delivery fee is ruled again for it, free delivery included. Left out, the order keeps the fee it was taken with. Only for a delivery that is not in a delivery slot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_zone_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderUpdate {
    /// The lines the order has from now on: every product it keeps, with its quantity and answers, and any it adds. A line left out is removed. Left out altogether, the order's lines stay as they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<OrderUpdateItemsItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillment: Option<OrderUpdateFulfillment>,
    /// Whether the customer is told on WhatsApp. Left out, they are. The message only goes out while they can be written to freely, within 24 hours of their last message to the business: `customer_notified` says whether it did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
    /// For a point of sale the team operates: `true` lets the change leave a delivery under its minimum, as the team may. Left out, `false`: that is refused with `order.rejected`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_rules: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentProviderDetailsCard {
    pub brand: Option<String>,
    /// The last four digits, never more of the card.
    pub last_four: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentProviderDetails {
    /// How the provider says it was paid, in its own words: a card, or the bank transfer of the country.
    pub method_type: Option<String>,
    /// The card it was paid with. Null otherwise.
    pub card: Option<PaymentProviderDetailsCard>,
    /// How many installments the payer chose.
    pub installments: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentSettlement {
    /// The currency the business is settled in. Every amount here is in it.
    pub currency: String,
    /// What the payment was worth before the provider's fees.
    pub gross: Money,
    /// What the provider kept.
    pub fees: Money,
    /// What reaches the business. Null while the provider is still working it out.
    pub net: Option<Money>,
    /// The net once refunds and chargebacks took theirs.
    pub net_after_refunds: Option<Money>,
    /// The day the provider estimates the money can be withdrawn, as `YYYY-MM-DD`.
    pub available_on: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentPays {
    /// One of `order`, `booking`, `enrollment`, `membership`, `work_order`, `table_reservation`.
    pub r#type: String,
    pub id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentTransfer {
    pub alias: Option<String>,
    pub cvu: String,
    /// Who holds the CVU, as the customer's bank shows it before they send the money.
    pub holder: Option<String>,
}

/// Money asked of a customer, or collected from them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Payment {
    pub id: String,
    /// Always `payment`.
    pub object: String,
    pub location_id: String,
    /// `pending` waits for the customer to pay; `pending_review` waits for the team: a transfer the customer reported, or a charge to check with the provider (it came for another amount, or twice); `paid` was collected; `refund_processing` is being given back; `refunded` was given back in full; `disputed` is a charge the customer contested; `failed`, `canceled` and `expired` collected nothing. One of `pending`, `pending_review`, `paid`, `refund_processing`, `refunded`, `disputed`, `failed`, `canceled`, `expired`.
    pub status: String,
    /// How it was paid: for a payment the team recorded, and for a live charge the team took at the counter or in the panel (`card`, or `bank_transfer` for a QR or CVU transfer). Null for one the customer paid online from a link. One of `cash`, `bank_transfer`, `card`, `other`.
    pub method: Option<String>,
    /// Who handled the money: `manual` was recorded by the team or by your system, `cresium`, `mercado_pago` and `stripe` collected it into the business's own account with them (a link the customer paid, or a live charge at the counter), and `other` is a provider the business used before. One of `manual`, `cresium`, `mercado_pago`, `stripe`, `other`.
    pub provider: String,
    /// What part it pays: a `deposit` to hold a booking, the `full` amount, a `recurring` fee of a membership, or an `adjustment` after a change. One of `deposit`, `full`, `recurring`, `adjustment`.
    pub kind: String,
    pub amount: Money,
    /// How much of it was given back to the customer.
    pub refunded: Money,
    /// What reached the business after the provider's fee. Null until the provider settles it, and for a manual payment.
    pub net: Option<Money>,
    /// What the provider kept. Null while `net` is.
    pub fee: Option<Money>,
    /// When the provider said the money was settled.
    pub settled_at: Option<String>,
    /// What the provider says of how the customer paid, once it has it. Null for a manual payment and while the provider has said nothing.
    pub provider_details: Option<PaymentProviderDetails>,
    /// What the payment left the business, as its provider tells it. Null for a manual payment and until the provider does.
    pub settlement: Option<PaymentSettlement>,
    /// Wonkka's own reference for the payment, the one the provider's records carry.
    pub reference: String,
    /// Your id for the payment, when your system recorded it. Use it to address the payment as `ext:<external_id>`.
    pub external_id: Option<String>,
    /// What it pays for: an order, a booking, an enrollment, a membership, a work order or the deposit of a table reservation, by its `id`. Null for a payment asked for on its own.
    pub pays: Option<PaymentPays>,
    pub customer_id: Option<String>,
    /// The invoice issued for it, when there is one.
    pub invoice_id: Option<String>,
    /// Where the customer pays, while the payment is `pending` and was asked for online. Null otherwise, and for a transfer: see `transfer`.
    pub checkout_url: Option<String>,
    /// How the customer pays a transfer to the business's CVU at Cresium, while the payment is `pending`: the alias and CVU to give them as they are. Null otherwise.
    pub transfer: Option<PaymentTransfer>,
    /// Until when it can be paid.
    pub expires_at: Option<String>,
    pub paid_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentConfirm {
    /// How the money arrived. Left out, `bank_transfer`. One of `cash`, `bank_transfer`, `card`, `other`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Your id for the payment, such as the bank's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether the customer gets the receipt on WhatsApp. Left out, the business's own rule decides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Payment>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for PaymentList {
    type Item = Payment;

    fn into_page(self) -> (Vec<Payment>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentReject {
    /// Why the transfer is not taken. The customer reads it.
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentRequest {
    /// The order: its `id`, or `ext:` followed by your `external_id` to ask payment for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<String>,
    /// The booking: its `id`, or `ext:` followed by your `external_id` to ask payment for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub booking_id: Option<String>,
    /// The enrollment, by its `id` to ask payment for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enrollment_id: Option<String>,
    /// The work order, by its `id` to ask payment for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_order_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentVoid {
    /// Why it is annulled. The team reads it in the payment.
    pub reason: String,
    /// Whether what it paid for goes back to waiting for payment (`true`) or stays confirmed (`false`). Left out, it stays confirmed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reopen: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductPaymentPricesItem {
    /// One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    pub payment_method: String,
    pub price: Money,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductScheduledPrice {
    pub price: Money,
    /// The day it holds from, as `YYYY-MM-DD` in the location's time zone.
    pub effective_on: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductComponentsItem {
    pub product_id: String,
    pub external_id: Option<String>,
    pub name: String,
    /// Units of it in one bundle.
    pub quantity: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductCategory {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductSoldOut {
    /// When it comes back by itself. Null: once someone says it is back.
    pub until: Option<String>,
}

/// Something the business sells.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Product {
    pub id: String,
    /// Always `product`.
    pub object: String,
    pub location_id: String,
    /// Your own code for the product (its SKU). Unique in the location. Use it to address the product as `ext:<external_id>`.
    pub external_id: Option<String>,
    pub name: String,
    /// Other names customers use for it; the WhatsApp assistant understands them and its search finds it by them. Up to 8, 40 characters each.
    pub alternate_names: Vec<String>,
    pub description: Option<String>,
    /// A public link to the product's photo, as customers get it on WhatsApp. It changes when the photo does. Null when it has none.
    pub image_url: Option<String>,
    /// `item` is sold as is. `family` groups variants and is never sold itself. `bundle` is sold at its own price and delivers other products. One of `item`, `family`, `bundle`.
    pub kind: String,
    /// The family this product is a variant of, if any.
    pub parent_id: Option<String>,
    /// What tells this variant apart inside its family.
    pub variant_label: Option<String>,
    /// The list price. Null when the product has no price yet.
    pub price: Option<Money>,
    /// Units on hand. Null when the product is not counted, or is sold by date.
    pub stock: Option<i64>,
    /// Units an order can still take: `stock` less what the orders being paid, prepared or already delivered hold. For a bundle, what its own count and its components' leave. Null when nothing limits it.
    pub available: Option<i64>,
    /// What the product costs paid a certain way, where that differs from `price`. Empty when it costs the same however it is paid.
    pub payment_prices: Vec<ProductPaymentPricesItem>,
    /// The next list price the business scheduled, which an order for that day or later already pays. Null when none is scheduled.
    pub scheduled_price: Option<ProductScheduledPrice>,
    /// What one unit of a bundle delivers. Empty for any other product.
    pub components: Vec<ProductComponentsItem>,
    /// The catalog category it is listed under.
    pub category: Option<ProductCategory>,
    /// Set while the business marked it as run out, whatever its `stock` says: `available` is 0 meanwhile. Null when it is not. One that comes back by itself sends no event.
    pub sold_out: Option<ProductSoldOut>,
    /// Whether customers can be offered the product.
    pub active: bool,
    /// Whether the business recommends it first.
    pub featured: bool,
    /// For food: who it suits, such as `gluten_free`, and the allergens it contains, such as `contains_milk`. Empty means the business has not said, never that it contains none. One of `gluten_free`, `vegan`, `vegetarian`, `lactose_free`, `contains_gluten`, `contains_milk`, `contains_egg`, `contains_fish`, `contains_shellfish`, `contains_peanuts`, `contains_nuts`, `contains_soy`, `contains_sesame`, `contains_sulphites`.
    pub food_labels: Vec<String>,
    /// What the business asks about each unit ordered, such as its scent or whether the customer brings a container. Send the answers picked in the order's `items[].answers`. Empty when it asks nothing.
    pub options: Vec<ProductOption>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductAvailabilityList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Product>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for ProductAvailabilityList {
    type Item = Product;

    fn into_page(self) -> (Vec<Product>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductAvailabilityRequestProductsItem {
    /// The product's `id`, or `ext:` followed by your `external_id`.
    pub product_id: String,
    /// `false` marks it sold out: nobody can order it, on WhatsApp, the digital menu, the counter or here. `true` puts it back.
    pub available: bool,
    /// For one sold out: `today` puts it back by itself the next morning, at 6 on the location's clock; `back` waits until it is made available again. Left out, `today`. One of `today`, `back`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductAvailabilityRequest {
    pub products: Vec<ProductAvailabilityRequestProductsItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductDeleted {
    pub id: String,
    /// Always `product`.
    pub object: String,
    pub deleted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Product>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for ProductList {
    type Item = Product;

    fn into_page(self) -> (Vec<Product>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductOptionAnswersItem {
    /// Send it as `answer_id` when creating an order.
    pub id: String,
    /// Your own id for the answer, unique in its option.
    pub external_id: Option<String>,
    pub label: String,
    /// What it adds to the price of each unit that takes it.
    pub surcharge: Money,
    /// A product of the catalog the answer adds to the order, one per unit that takes it, at that product's price.
    pub adds_product_id: Option<String>,
    /// Taken when the order does not answer the option.
    pub default: bool,
    /// False while it ran out: an order cannot take it until the business turns it back on.
    pub available: bool,
    /// The section the answer is listed under, such as a family of flavors.
    pub group: Option<String>,
}

/// Something the business asks about a product when it is ordered.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductOption {
    pub id: String,
    /// Your own id for the option, when you gave it one with `PUT /products/{id}/options`.
    pub external_id: Option<String>,
    /// The option's short name, as the business calls it.
    pub name: String,
    /// What the customer is asked.
    pub question: String,
    /// Whether an order must answer it. One with a default answer takes it when the order sends none.
    pub required: bool,
    /// How many answers a line may take. With 1, each unit takes one answer and the units of a line may answer differently.
    pub max_choices: i64,
    pub answers: Vec<ProductOptionAnswersItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductOptionsSyncRequest {
    /// Up to 20 options, by your ids.
    pub options: Vec<ProductOptionWrite>,
    /// Left out, nothing you did not name is touched. `true` makes the request the whole truth for what your system made: an option of the product you did not name stops being asked for it, and is deleted when it has an `external_id` and no other product or category uses it; an answer with an `external_id` that you did not name is deleted from the options you sent. Options and answers made in the panel, which have no `external_id`, are never deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace: Option<bool>,
}

/// What it adds to the price of each unit that takes it. Not together with `adds_product_id`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductOptionWriteAnswersItemSurcharge {
    pub amount: i64,
    /// Must be the workspace's currency.
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductOptionWriteAnswersItem {
    /// Your own id for the answer, unique in its option. It decides which answer is updated; a new one adds an answer.
    pub external_id: String,
    /// Required for a new answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// What it adds to the price of each unit that takes it. Not together with `adds_product_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surcharge: Option<ProductOptionWriteAnswersItemSurcharge>,
    /// A product sold as is that the answer adds to the order, one per unit that takes it: its `id`, or `ext:` followed by your `external_id`. `null` stops adding it.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub adds_product_id: Option<Option<String>>,
    /// Taken when the order does not answer the option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<bool>,
    /// False while it ran out: kept, but no order can take it. Left out, a new answer is available and an existing one keeps what it had.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
    /// The section the answer is listed under, such as a family of flavors. `null` takes it out of its section.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub group: Option<Option<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductOptionWrite {
    /// Your own id for the option, unique in the location. It decides which option is updated; a new one creates an option.
    pub external_id: String,
    /// The option's short name, as the business calls it. Required for a new option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What the customer is asked. Required for a new option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// Whether an order must answer it. True for a new option when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// How many answers a line may take; 1 for a new option when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_choices: Option<i64>,
    /// How many answers this product takes, when it is not the option's `max_choices`: a 1/4 kg takes 3 flavors where the kilo takes 4. Only with several answers allowed. `null` goes back to the option's own; left out, it stays as it is.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub product_max_choices: Option<Option<i64>>,
    /// The answers to add or update, by your ids. A new option needs at least one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers: Option<Vec<ProductOptionWriteAnswersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductStockAdjustRequest {
    /// Units that came in (positive) or went out (negative). The product's count moves by this much, whatever it is now.
    pub delta: i64,
    /// Why. `received`: stock came in. `sold_elsewhere`: units sold outside Wonkka, at a counter or another channel. `damaged`: broken, expired or lost. `count`: a recount found a difference. `correction`: anything else. One of `received`, `sold_elsewhere`, `damaged`, `correction`, `count`.
    pub reason: String,
    /// A line the team reads in the product's stock history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Your own id for the adjustment. Sending the same one again for the product moves nothing and answers with the product as it is, so a retry is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

/// What a sync changed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductSync {
    /// Always `product_sync`.
    pub object: String,
    /// Products that did not exist.
    pub created: i64,
    /// Products that were changed.
    pub updated: i64,
    /// Products left as they were; each result says why.
    pub skipped: i64,
    /// Images Wonkka is copying in the background.
    pub images_queued: i64,
    /// One per product sent, in the order they were sent.
    pub results: Vec<ProductSyncResult>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductSyncRequest {
    /// From 1 to 100 products.
    pub products: Vec<ProductWrite>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductSyncResult {
    pub external_id: String,
    /// The product's id in Wonkka; null when it was skipped.
    pub id: Option<String>,
    /// One of `created`, `updated`, `skipped`.
    pub status: String,
    /// Why it was skipped. `name_and_price_required`: the code is new and a product cannot be created without both (a family needs its name). `is_a_family`: the code belongs to a family, which groups variants and is not sold itself. `not_a_family`: it was sent as a family and the code belongs to a product. `advanced_catalog_required`: families, variants and bundles need the advanced catalog, which the workspace does not have. `parent_rejected`: no family has that `parent_external_id`, or another of its variants already has the label. `in_use`: it cannot be withdrawn while an answer of a product option adds it to orders. `components_rejected`: a bundle's `components` name a product that does not exist, a family, another bundle, a product sold by date or the bundle itself, or a product that is not a bundle yet was sent as one without them. `cannot_be_bundle`: the product is sold by date, or another bundle delivers it. `external_id_taken`: the code belongs to a service or a class of the location. One of `name_and_price_required`, `is_a_family`, `not_a_family`, `advanced_catalog_required`, `parent_rejected`, `in_use`, `components_rejected`, `cannot_be_bundle`, `external_id_taken`.
    pub reason: Option<String>,
    /// True when a `stock` was sent for a product sold by date, whose stock lives in each date.
    pub stock_ignored: bool,
}

/// The list price, in the minor unit. Required to create a product.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductWritePrice {
    pub amount: i64,
    /// Must be the workspace's currency.
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductWriteComponentsItem {
    /// The product one bundle delivers: its `id`, or `ext:` followed by your `external_id`. It may come earlier in the same request.
    pub product_id: String,
    /// Units of it in one bundle.
    pub quantity: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductWritePaymentPricesItemPrice {
    pub amount: i64,
    /// Must be the workspace's currency.
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductWritePaymentPricesItem {
    /// One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    pub payment_method: String,
    pub price: ProductWritePaymentPricesItemPrice,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductWrite {
    /// Your own code for the product. It decides which product is updated; a new code creates one.
    pub external_id: String,
    /// Required to create a product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Other names customers use for it; the WhatsApp assistant understands them and its search finds it by them. Up to 8, 40 characters each. The list replaces the one stored, without repeats or the name itself; send it empty to clear them. Left out, they stay as they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternate_names: Option<Vec<String>>,
    /// The list price, in the minor unit. Required to create a product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<ProductWritePrice>,
    /// Created when the location has no category by that name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Units on hand; `null` stops counting. Left as it is when omitted, and for products sold by date.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub stock: Option<Option<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the business recommends it first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured: Option<bool>,
    /// For food: who it suits and the allergens it contains. The list replaces the one it had; left out, it stays. A dish that is `gluten_free` cannot also be `contains_gluten`. Families take none: each variant has its own. One of `gluten_free`, `vegan`, `vegetarian`, `lactose_free`, `contains_gluten`, `contains_milk`, `contains_egg`, `contains_fish`, `contains_shellfish`, `contains_peanuts`, `contains_nuts`, `contains_soy`, `contains_sesame`, `contains_sulphites`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub food_labels: Option<Vec<String>>,
    /// `false` withdraws the product: customers are no longer offered it, and its history stays. `true` brings it back. Withdrawing a family withdraws its variants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// `family` creates or updates a family: a name that groups variants, with no price or stock of its own. `bundle` creates a bundle or turns a product into one: it is sold at its own price and delivers its `components`. Left out, a product sold as is, and a bundle stays a bundle. A product never becomes a family, nor a family a product. One of `item`, `family`, `bundle`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// What one unit of a bundle delivers, only with `kind` set to `bundle`. The list replaces the one the bundle had; left out, a bundle keeps its components. Each one is a product sold as is, counted from its own stock: not a family, another bundle or a product sold by date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<ProductWriteComponentsItem>>,
    /// The `external_id` of the family this product is a variant of; the family may come earlier in the same request. `null` takes it out of its family. Left as it is when omitted.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub parent_external_id: Option<Option<String>>,
    /// What tells this variant apart inside its family, unique in it. Only for a product with a family.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub variant_label: Option<Option<String>>,
    /// What the product costs paid a certain way. The list replaces the one the product had: send it empty to charge `price` however it is paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_prices: Option<Vec<ProductWritePaymentPricesItem>>,
    /// A public `http(s)` address of a JPEG or PNG. Wonkka copies it in the background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfessionalWorkingHoursItem {
    /// The day of the week, from 0 (Sunday) to 6 (Saturday).
    pub day_of_week: i64,
    /// When it opens, as `HH:MM` in the location's time zone.
    pub start_time: String,
    /// When it closes, as `HH:MM` in the location's time zone.
    pub end_time: String,
}

/// Someone of the team who attends bookings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Professional {
    pub id: String,
    /// Always `professional`.
    pub object: String,
    pub location_id: String,
    pub name: String,
    /// Other names customers call this person by; the WhatsApp assistant understands them and its search finds the person by any of them. Up to 8, 40 characters each.
    pub alternate_names: Vec<String>,
    /// Their photo, when they have one.
    pub avatar_url: Option<String>,
    /// `active` takes bookings; `inactive` is on leave and takes none for now; `archived` no longer works there. One of `active`, `inactive`, `archived`.
    pub status: String,
    /// The services this person attends.
    pub service_ids: Vec<String>,
    /// The hours they usually work each week, in the location's time zone: their own when they have any, else the location's. Their hours changes (`GET /hours-changes`) replace them on their dates, and on the dates of one of the location's they work only what it leaves open. `GET /services/{id}/availability` reads all of it.
    pub working_hours: Vec<ProfessionalWorkingHoursItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfessionalList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Professional>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for ProfessionalList {
    type Item = Professional;

    fn into_page(self) -> (Vec<Professional>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// What it does to each unit it applies to.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PromotionDiscount {
    /// `percentage` takes a share off each unit, `fixed` an amount off each unit, and `price` sets what each unit costs. One of `percentage`, `fixed`, `price`.
    pub r#type: String,
    /// The share taken off, for `percentage`: 10 is 10%.
    pub percent: Option<f64>,
    /// The amount off each unit for `fixed`, or the unit's price for `price`.
    pub amount: Option<Money>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PromotionHours {
    pub start_time: String,
    pub end_time: String,
}

/// A discount the business gives without a code. Each line takes the one promotion that saves the most; promotions never add up with each other or with a discount code.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Promotion {
    pub id: String,
    /// Always `promotion`.
    pub object: String,
    pub location_id: String,
    pub name: String,
    /// `active` applies to orders; `inactive` is switched off. One of `active`, `inactive`.
    pub status: String,
    /// What it does to each unit it applies to.
    pub discount: PromotionDiscount,
    /// Whether it applies to every product; otherwise only to `product_ids` and `category_ids`.
    pub applies_to_all: bool,
    pub product_ids: Vec<String>,
    pub category_ids: Vec<String>,
    /// Products inside what it targets that never take it; they still count toward its minimums.
    pub excluded_product_ids: Vec<String>,
    pub excluded_category_ids: Vec<String>,
    /// Units of what it targets the order needs; 1 is any amount.
    pub min_quantity: i64,
    /// Units past which it stops; null is no limit.
    pub max_quantity: Option<i64>,
    /// What the products it targets must add up to; 0 is any amount.
    pub min_subtotal: Money,
    /// The ways of paying it runs for. Empty is any. One of `online`, `online_transfer`, `bank_transfer`, `cash`.
    pub payment_methods: Vec<String>,
    /// The days it runs on in the location's week, 0 being Sunday.
    pub weekdays: Vec<i64>,
    /// The hours it runs at on those days, on the location's clock; null is all day. Hours that end at or before they start go on past midnight.
    pub hours: Option<PromotionHours>,
    /// When it applies, no other promotion runs on the same order.
    pub exclusive: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PromotionList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Promotion>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for PromotionList {
    type Item = Promotion;

    fn into_page(self) -> (Vec<Promotion>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuoteCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

/// What the assistant quoted a customer before their order, kept as the PDF it sent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Quote {
    pub id: String,
    /// Always `quote`.
    pub object: String,
    /// What the quote is called, as its PDF prints it.
    pub reference: String,
    pub location_id: String,
    /// Who it was quoted for. Null for someone who was not a customer of the business yet and never confirmed it.
    pub customer: Option<QuoteCustomer>,
    /// What the quote adds up to. Before delivery when it was sent ahead of the customer saying how they get their order.
    pub total: Money,
    /// The order it became, once the customer confirmed it. Null until then.
    pub order_id: Option<String>,
    /// The quote as a PDF, as the customer received it. A public link: anyone who has it opens it, without the API key.
    pub pdf_url: String,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuoteList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Quote>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for QuoteList {
    type Item = Quote;

    fn into_page(self) -> (Vec<Quote>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// Whose it is. Their name and phone are read from `GET /customers/{id}`, with its own scope.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordRequestCustomer {
    pub id: String,
    pub external_id: Option<String>,
}

/// The record type.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordRequestType {
    pub id: String,
    /// What the business calls it. Null when the type is `restricted`.
    pub name: Option<String>,
    /// Whether only some of the team may read its records. Its name then stays out of the API.
    pub restricted: bool,
}

/// A link a customer fills in a record from.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordRequest {
    pub id: String,
    /// Always `record_request`.
    pub object: String,
    pub location_id: String,
    /// Whose it is. Their name and phone are read from `GET /customers/{id}`, with its own scope.
    pub customer: RecordRequestCustomer,
    /// Who it is about, when it is someone the customer books for, such as their son. Null: the customer themselves.
    pub attendee_name: Option<String>,
    /// The record type.
    pub r#type: RecordRequestType,
    pub booking_id: Option<String>,
    /// `open` waits for the customer; `completed` was answered; `expired` ran past `expires_at`; `canceled` was called off. One of `open`, `completed`, `expired`, `canceled`.
    pub status: String,
    /// The page where the customer fills in and signs the record. Whoever has it can answer for them: give it to the customer alone. Null once it is not `open`.
    pub url: Option<String>,
    /// With `send`: `queued` is on its way on WhatsApp; `not_sent` could not go (the customer has no WhatsApp here or opted out, or the business turned that message off), so give them the `url` yourself. Null when it was not asked to be sent. One of `queued`, `not_sent`.
    pub delivery: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub expires_at: String,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordRequestCreate {
    /// Who is asked: the customer's `id`, or `ext:` followed by your `external_id`.
    pub customer_id: String,
    /// Which record, from `GET /record-types`: one whose `customer_fills` is true.
    pub record_type_id: String,
    /// The customer's booking it is for, by its `id` or `ext:` and your `external_id`. The record then shows with that visit. When the booking is for someone else (`attendee_name`), the record asked for is theirs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub booking_id: Option<String>,
    /// Whose record it is, when it is someone the customer books for and there is no booking to say so. Leave it out with `booking_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attendee_name: Option<String>,
    /// Whether Wonkka sends the link to the customer on WhatsApp. Left out or `false`, nothing is sent and `url` is yours to give them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send: Option<bool>,
}

/// A kind of record the business keeps about its customers, with its rules. Its document and fields are not part of the API.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordType {
    pub id: String,
    /// Always `record_type`.
    pub object: String,
    pub location_id: String,
    /// What the business calls it. Null when the type is `restricted`: the panel shows which one has this `id`.
    pub name: Option<String>,
    /// Whether only some of the team may read its records (managers, or who wrote each one). Its name and its records stay out of the API; whether a customer has it does not.
    pub restricted: bool,
    /// `once`: one in force per customer, such as a medical clearance. `visit`: an entry per visit, which is never asked for and never expires. One of `once`, `visit`.
    pub frequency: String,
    /// Whether the customer fills it in from a link, which is what `POST /record-requests` gives. Otherwise only the team does, in the panel.
    pub customer_fills: bool,
    /// `never` expires; `months` after its date (`validity_months`); or on the `date` written on each record. One of `never`, `months`, `date`.
    pub expiry: String,
    /// How long it is valid, when `expiry` is `months`.
    pub validity_months: Option<i64>,
    /// Whether the customer is asked for a new one on WhatsApp before it expires.
    pub reminds_expiry: bool,
    /// What a booking does when the customer has none in force. `ask` sends them the link after booking. `require` refuses what the customer books on their own until it is complete, with the assistant or with `POST /bookings` (`booking.rejected`); the team still can, and so does `override_rules`. An enrollment made with `POST /enrollments` is the team's, and is not stopped. One of `none`, `ask`, `require`.
    pub booking_rule: String,
    /// The services `booking_rule` is about. Null: every service, or no rule.
    pub booking_service_ids: Option<Vec<String>>,
    /// `block`: the door does not let in who has none in force (`record_required` in an access check). One of `none`, `block`.
    pub access_rule: String,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordTypeList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<RecordType>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for RecordTypeList {
    type Item = RecordType;

    fn into_page(self) -> (Vec<RecordType>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// Money of a payment that goes back to the customer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Refund {
    pub id: String,
    /// Always `refund`.
    pub object: String,
    pub payment_id: String,
    pub location_id: String,
    /// `pending` is on its way back to the customer; `completed` reached them; `failed` did not go through; `in_review` waits for the team: to check it with the provider. One of `pending`, `completed`, `failed`, `in_review`.
    pub status: String,
    pub amount: Money,
    /// Why the money goes back, as the team wrote it.
    pub reason: String,
    pub requested_at: Option<String>,
    pub completed_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

/// How much goes back, in the payment's currency: a part of it. Left out, everything of the payment not given back yet.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RefundCreateAmount {
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RefundCreate {
    /// How much goes back, in the payment's currency: a part of it. Left out, everything of the payment not given back yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<RefundCreateAmount>,
    /// Why the money goes back. The team reads it in the payment.
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RefundList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Refund>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for RefundList {
    type Item = Refund;

    fn into_page(self) -> (Vec<Refund>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RentalExtend {
    /// How many periods to add, of the kind it was booked by (its `stay_unit`), for a rental sold that way. Send this or `ends_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_units: Option<i64>,
    /// When it ends now, in ISO 8601: one of the ends `GET /bookings/{id}/extension` lists. The end the booking already has changes nothing, so sending this again is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<String>,
    /// Whether the customer is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RentalExtensionOptionsItem {
    /// When it would end: what `POST /bookings/{id}/extend` takes as `ends_at`.
    pub ends_at: String,
    /// How many periods that adds; null for a rental by the hour.
    pub added_units: Option<i64>,
    /// What that adds to the booking's total.
    pub price: Money,
}

/// Until when a rental can be kept, and what that costs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RentalExtension {
    /// Always `rental_extension`.
    pub object: String,
    pub booking_id: String,
    /// When the rental ends now.
    pub ends_at: String,
    /// Every end it can be kept until, soonest first; empty when its unit is taken right after.
    pub options: Vec<RentalExtensionOptionsItem>,
}

/// Another period a rental is sold by, at its own price.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RentalRate {
    /// What one period of this rate is. Neither the rental's own `unit` nor another rate's. One of `day`, `night`, `week`, `half_month`, `month`.
    pub unit: String,
    pub price: Money,
    /// The fewest periods it is rented for.
    pub min_units: i64,
    /// The most periods it is rented for; null: no limit of its own, up to 90 days or nights, 52 weeks, 24 half months or 12 months.
    pub max_units: Option<i64>,
}

/// What one period of this rate costs, in the minor unit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RentalRateWritePrice {
    pub amount: i64,
    /// Must be the workspace's currency.
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RentalRateWrite {
    /// What one period of this rate is. Neither the rental's own `unit` nor another rate's. One of `day`, `night`, `week`, `half_month`, `month`.
    pub unit: String,
    /// What one period of this rate costs, in the minor unit.
    pub price: RentalRateWritePrice,
    /// The fewest periods it is rented for. Left out, 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_units: Option<i64>,
    /// The most periods it is rented for. Left out or null, no limit of its own: up to 90 days or nights, 52 weeks, 24 half months or 12 months.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub max_units: Option<Option<i64>>,
}

/// How a rental sold by dates works.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RentalTerms {
    /// What one period is, and what the price is for: a `day` (a bike, a car), a `night` (a cabin), a `week`, a `half_month` of 15 days or a `month`, from a date to the same one of the next month (a parking space). One of `day`, `night`, `week`, `half_month`, `month`.
    pub unit: String,
    /// When it is handed over on its first day, as `HH:MM` in the location's time zone.
    pub start_time: String,
    /// When it comes back, as `HH:MM`. No later than `start_time`, it ends on the date its last period is complete: one night, the next day; one month from the 5th, the 5th. Later than `start_time`, on the date before: one day comes back the same day. By the night it is never later.
    pub end_time: String,
    /// The fewest periods it is rented for.
    pub min_units: i64,
    /// The most periods it is rented for; null: no limit of its own, up to 90 days or nights, 52 weeks, 24 half months or 12 months.
    pub max_units: Option<i64>,
    /// Whether it only starts and ends while the location is open.
    pub within_hours: bool,
    /// The other periods it is sold by, each at its own price; empty when it is sold only by its `unit`.
    pub other_rates: Vec<RentalRate>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RentalTermsWrite {
    /// What one period is, and what the price is for: a `day` (a bike, a car), a `night` (a cabin), a `week`, a `half_month` of 15 days or a `month`, from a date to the same one of the next month (a parking space). One of `day`, `night`, `week`, `half_month`, `month`.
    pub unit: String,
    /// When it is handed over on its first day, as `HH:MM` in the location's time zone.
    pub start_time: String,
    /// When it comes back, as `HH:MM`. No later than `start_time`, it ends on the date its last period is complete: one night, the next day; one month from the 5th, the 5th. Later than `start_time`, on the date before: one day comes back the same day. By the night it is never later.
    pub end_time: String,
    /// The fewest periods it is rented for. Left out, 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_units: Option<i64>,
    /// The most periods it is rented for. Left out or null, no limit of its own: up to 90 days or nights, 52 weeks, 24 half months or 12 months.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub max_units: Option<Option<i64>>,
    /// Whether it only starts and ends while the location is open. `false` for a place that takes guests on a day its desk is closed. Left out, `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub within_hours: Option<bool>,
    /// The other periods it is sold by, each at its own price: a bed by the night that is also rented by the week and by the month. They share its hours and its units. The list replaces the saved one, and an empty one removes them. Left out, the saved ones stay, except one with the `unit` you send as the rental's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_rates: Option<Vec<RentalRateWrite>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceCategory {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceScheduledPrice {
    pub price: Money,
    /// The day it holds from, as `YYYY-MM-DD` in the location's time zone.
    pub effective_on: String,
}

/// What the business asks ahead to hold a time of this service.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServicePrepayment {
    /// What a booking must pay ahead: nothing, a deposit, or the full price. One of `none`, `deposit`, `full`.
    pub requirement: String,
    /// The deposit at the service's price, when `requirement` is `deposit`.
    pub deposit: Option<Money>,
}

/// The service's cancellation policy.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceCancellation {
    /// How long before the start a customer may still cancel and get money back. 0: no deadline.
    pub deadline_minutes: i64,
    /// How much of what was paid goes back when they cancel in time, from 0 to 100.
    pub refund_percent: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceResourcesItem {
    pub id: String,
    pub name: String,
}

/// Something customers book a time for.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Service {
    pub id: String,
    /// Always `service`.
    pub object: String,
    pub location_id: String,
    /// Your own code for the service, when it has one. Unique in the location. Use it to address the service as `ext:<external_id>`.
    pub external_id: Option<String>,
    /// An appointment with the business, or something it rents out. One of `appointment`, `rental`.
    pub kind: String,
    pub name: String,
    /// Other names customers use for it; the WhatsApp assistant understands them and its search finds it by them. Up to 8, 40 characters each.
    pub alternate_names: Vec<String>,
    /// Where it is given: `business`, the customer comes; `customer`, the business goes to the customer's address, which `createBooking` then asks for in `visit`. One of `business`, `customer`.
    pub place: String,
    /// Whether customers can book it now: false once it is switched off or left without a price. Lists return only bookable services; an event's data may carry one that is not.
    pub bookable: bool,
    pub description: Option<String>,
    /// The service's photo, when it has one.
    pub image_url: Option<String>,
    pub category: Option<ServiceCategory>,
    /// How long a booking of it lasts. 1440 for a rental by dates: `rental_terms` says how it is sold.
    pub duration_minutes: Option<i64>,
    /// Set when it is rented by dates: it is booked by dates (`rental_starts` of its availability, `stay_units` of a booking) and not by the hour. Null for an appointment or a rental by the hour.
    pub rental_terms: Option<RentalTerms>,
    /// What it costs. With `rental_terms`, what one period of its `unit` costs; the ones in `other_rates` have their own price.
    pub price: Option<Money>,
    /// The next list price the business scheduled, which a booking for that day or later already pays. Null when none is scheduled.
    pub scheduled_price: Option<ServiceScheduledPrice>,
    /// What the business asks ahead to hold a time of this service.
    pub prepayment: ServicePrepayment,
    /// The ways a customer can pay ahead at this location: what `payment_method` takes when creating a booking. Empty when the location takes no payment ahead. One of `online`, `online_transfer`, `bank_transfer`.
    pub payment_methods: Vec<String>,
    /// The service's cancellation policy.
    pub cancellation: ServiceCancellation,
    /// Whether a booking must say who attends it: send a `professional_id` when creating one.
    pub requires_professional: bool,
    /// Whether a booking takes one of the service's units. Send a `resource_id` to choose it; left out, the first free one is given.
    pub requires_resource: bool,
    /// The units of the service that can be booked (courts, rooms); empty when it has none.
    pub resources: Vec<ServiceResourcesItem>,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<Service>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for ServiceList {
    type Item = Service;

    fn into_page(self) -> (Vec<Service>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// What a sync changed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceSync {
    /// Always `service_sync`.
    pub object: String,
    /// Services that did not exist.
    pub created: i64,
    /// Services that were changed.
    pub updated: i64,
    /// Services left as they were; each result says why.
    pub skipped: i64,
    /// One per service sent, in the order they were sent.
    pub results: Vec<ServiceSyncResult>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceSyncRequest {
    /// From 1 to 50 services.
    pub services: Vec<ServiceWrite>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceSyncResult {
    pub external_id: String,
    /// The service's id in Wonkka; null when it was skipped.
    pub id: Option<String>,
    /// One of `created`, `updated`, `skipped`.
    pub status: String,
    /// Why it was skipped. `name_duration_and_price_required`: the code is new and a service cannot be created without the three (a rental by dates needs no duration). `kind_cannot_change`: the `kind` sent is not the service's own. `external_id_taken`: something else of the location's catalog (a product, a class or a plan) already has that code. `rejected`: the business's own rules refused it; `detail` says why. One of `name_duration_and_price_required`, `kind_cannot_change`, `external_id_taken`, `rejected`.
    pub reason: Option<String>,
    /// With `rejected`, why, in the workspace's language and as the panel says it. With `created` or `updated`, set only when the service was saved but could not be withdrawn or brought back: why `active` was left as it was. Null otherwise.
    pub detail: Option<String>,
}

/// The list price, in the minor unit. Required to create a service. With `rental_terms`, it is the price of one period of its `unit`; the ones in `other_rates` have their own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceWritePrice {
    pub amount: i64,
    /// Must be the workspace's currency.
    pub currency: String,
}

/// The deposit, when `requirement` is `deposit`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceWritePrepaymentDeposit {
    pub amount: i64,
    /// Must be the workspace's currency.
    pub currency: String,
}

/// What the business asks ahead to hold a time of this service.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceWritePrepayment {
    /// What a booking must pay ahead: nothing, a deposit, or the full price. Asking for money ahead needs a way to collect it online. One of `none`, `deposit`, `full`.
    pub requirement: String,
    /// The deposit, when `requirement` is `deposit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit: Option<ServiceWritePrepaymentDeposit>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceWrite {
    /// Your own code for the service. It decides which service is updated; a new code creates one.
    pub external_id: String,
    /// What a new service is: an appointment (the default) or something rented out, which one sent with `rental_terms` always is. A service never changes kind. One of `appointment`, `rental`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Required to create a service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Other names customers use for it; the WhatsApp assistant understands them and its search finds it by them. Up to 8, 40 characters each. The list replaces the one stored, without repeats or the name itself; send it empty to clear them. Left out, they stay as they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternate_names: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// How long a booking of it lasts. Required to create a service. A rental by dates (`rental_terms`) does not need it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_minutes: Option<i64>,
    /// The list price, in the minor unit. Required to create a service. With `rental_terms`, it is the price of one period of its `unit`; the ones in `other_rates` have their own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<ServiceWritePrice>,
    /// Set to rent it by dates instead of by the hour: a cabin, a car. The object replaces the terms the rental had, except `other_rates`, which stay when they are left out. `null` goes back to renting it by the hour and needs `duration_minutes`. Left out, nothing changes. Bookings already made stay as they are.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub rental_terms: Option<Option<RentalTermsWrite>>,
    /// `false` withdraws the service: it can no longer be booked, and its history stays. `true` brings it back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Whether a booking must say who attends it. The location needs at least one professional for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_professional: Option<bool>,
    /// What the business asks ahead to hold a time of this service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prepayment: Option<ServiceWritePrepayment>,
}

/// One change of a product's count, said by difference.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StockAdjustment {
    pub id: String,
    /// Always `stock_adjustment`.
    pub object: String,
    pub product_id: String,
    pub location_id: String,
    /// Your own id for the adjustment, when you sent one.
    pub external_id: Option<String>,
    /// Units that came in (positive) or went out (negative).
    pub delta: i64,
    /// The product's count right after it.
    pub stock: i64,
    /// One of `received`, `sold_elsewhere`, `damaged`, `correction`, `count`.
    pub reason: String,
    pub note: Option<String>,
    /// Who made it: an API key, or someone of the team from the panel. One of `api`, `panel`.
    pub source: String,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StockAdjustmentList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<StockAdjustment>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for StockAdjustmentList {
    type Item = StockAdjustment;

    fn into_page(self) -> (Vec<StockAdjustment>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SurveyResponseCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SurveyResponseAboutItemService {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SurveyResponseAboutItemProfessional {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SurveyResponseAboutItem {
    /// One of `booking`, `rental`, `class`, `order`.
    pub r#type: String,
    /// The booking or rental it is about.
    pub booking_id: Option<String>,
    /// The class enrollment it is about.
    pub enrollment_id: Option<String>,
    /// The order it is about.
    pub order_id: Option<String>,
    pub service: Option<SurveyResponseAboutItemService>,
    pub professional: Option<SurveyResponseAboutItemProfessional>,
    /// When the visit ended or the order was delivered.
    pub ended_at: String,
}

/// A customer's answer to a satisfaction survey.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SurveyResponse {
    pub id: String,
    /// Always `survey_response`.
    pub object: String,
    pub location_id: String,
    /// `service` asks how a visit or an order went; `agent` asks whether chatting with the assistant helped. One of `service`, `agent`.
    pub kind: String,
    /// What the customer tapped: `great`, `good` or `poor` for a `service` survey; `helpful` or `unhelpful` for an `agent` one. One of `great`, `good`, `poor`, `helpful`, `unhelpful`.
    pub rating: String,
    /// What they wrote after rating, when they did.
    pub comment: Option<String>,
    /// What the question named, as the customer read it.
    pub subject: Option<String>,
    pub customer: Option<SurveyResponseCustomer>,
    /// What the survey asked about: one entry per visit or order it covered. Empty for an `agent` survey.
    pub about: Vec<SurveyResponseAboutItem>,
    /// The conversation the customer answered in.
    pub conversation_id: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub asked_at: String,
    /// A moment in UTC, in ISO 8601.
    pub responded_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SurveyResponseList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<SurveyResponse>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for SurveyResponseList {
    type Item = SurveyResponse;

    fn into_page(self) -> (Vec<SurveyResponse>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableAvailabilityTimesItem {
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// The same, on the location's clock.
    pub time: String,
    /// Whether a table for them is free and a customer may still reserve that time.
    pub available: bool,
}

/// When a group gets a table on a day.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableAvailability {
    /// Always `table_availability`.
    pub object: String,
    pub location_id: String,
    /// The day, as `YYYY-MM-DD` in the location's time zone.
    pub date: String,
    pub guests: i64,
    /// The time zone the location keeps its hours in.
    pub timezone: String,
    /// The day's times. Empty when the location is closed.
    pub times: Vec<TableAvailabilityTimesItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillTable {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillWaitersItem {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillOrdersItem {
    pub id: String,
    pub reference: String,
    pub total: Money,
    pub balance: Money,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillCall {
    /// A moment in UTC, in ISO 8601.
    pub requested_at: String,
    pub reason: String,
}

/// What the people at a table owe, from when they sit until they leave.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBill {
    pub id: String,
    /// Always `table_bill`.
    pub object: String,
    pub location_id: String,
    /// `open` while people are at the table; `closed` once it was freed. One of `open`, `closed`.
    pub status: String,
    /// Where they sit. Null for a bill at no table, as one kept at the bar.
    pub table: Option<TableBillTable>,
    /// Who it is for, when it was opened at no table. It stays once they sit down.
    pub name: Option<String>,
    /// People at the table. Null until someone says.
    pub guests: Option<i64>,
    /// Of them, those who pay no cover charge, such as children.
    pub exempt_guests: i64,
    /// Who serves it, the first one first.
    pub waiters: Vec<TableBillWaitersItem>,
    /// The orders on it, oldest first, without the cancelled ones. Read one's items with `GET /orders/{id}`.
    pub orders: Vec<TableBillOrdersItem>,
    /// The discount code all its orders are priced with.
    pub discount_code: Option<String>,
    /// What its orders add up to, cover charge included.
    pub total: Money,
    /// What was collected of it, less what was given back.
    pub paid: Money,
    /// What is still owed.
    pub balance: Money,
    /// What was left as a tip. It is never part of `total`.
    pub tips: Money,
    /// They asked for someone at the table, and for what. Null once attended.
    pub call: Option<TableBillCall>,
    /// When they asked for the bill.
    pub bill_requested_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub opened_at: String,
    pub closed_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// When the bill itself last changed. Its orders and their payments keep their own.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillCreate {
    /// The table, from `GET /tables`. Leave it out and send `name` for a bill at no table.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_id: Option<String>,
    /// Who a bill at no table is for, as one kept at the bar. It has at least one letter. `moveTableBill` takes it to a table once they sit down.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// People at the table, whom the cover charge counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<i64>,
    /// Of them, those who pay no cover charge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_guests: Option<i64>,
    /// Who serves it, from `waiters` of `GET /dining-settings`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiter_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<TableBill>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for TableBillList {
    type Item = TableBill;

    fn into_page(self) -> (Vec<TableBill>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillMove {
    /// Where they sit now. A table with an open bill of its own joins it.
    pub table_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillOrderItemsItemAnswersItem {
    /// The `id` of an answer of one of the product's `options`.
    pub answer_id: String,
    /// How many units of the line take it. Left out, all of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillOrderItemsItem {
    /// The product's `id`, or `ext:` followed by your `external_id`.
    pub product_id: String,
    pub quantity: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// The answers to the product's `options`. An option left unanswered takes its default; a required one without a default must be answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers: Option<Vec<TableBillOrderItemsItemAnswersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillOrder {
    /// Your own id for the order. Sending the same one again places nothing new and answers with the order already placed, so a retry is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Who orders: the customer's `id`, or `ext:` followed by your `external_id`. Left out, nobody in particular.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    pub items: Vec<TableBillOrderItemsItem>,
    /// For the kitchen, about the whole order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// What was collected, without the tip. Left out, it is everything the bill still owes. It pays the oldest orders first.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillPaymentAmount {
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillPaymentTipAmount {
    pub amount: i64,
    pub currency: String,
}

/// What they left on top, kept apart from the sale.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillPaymentTip {
    pub amount: TableBillPaymentTipAmount,
    /// How the tip was left. Left out, like the payment. One of `cash`, `bank_transfer`, `card`, `other`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Whose it is, shared in equal parts. Left out, of who serves the table; with nobody serving, the whole team's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiter_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillPayment {
    /// How it was paid. One of `cash`, `bank_transfer`, `card`, `other`.
    pub method: String,
    /// What was collected, without the tip. Left out, it is everything the bill still owes. It pays the oldest orders first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<TableBillPaymentAmount>,
    /// What they left on top, kept apart from the sale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tip: Option<TableBillPaymentTip>,
    /// `true` frees the table once nothing is owed. Left out, it stays open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close: Option<bool>,
    /// Your id for the payment. Sending the same one again records nothing new, so a retry is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableBillUpdate {
    /// People at the table now. Their cover charges are added to the bill or taken off it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<i64>,
    /// Of them, those who pay no cover charge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_guests: Option<i64>,
    /// Who serves it from now on, all of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiter_ids: Option<Vec<String>>,
    /// `true` tells the team the table asked for the bill; `false` that somebody took it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_requested: Option<bool>,
    /// Somebody went to the table that was calling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_answered: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservationCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservationTable {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservationArea {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservationDeposit {
    pub total: Money,
    /// What the business collected and still keeps, online or by hand: everything collected less `refunded`.
    pub paid: Money,
    /// What was given back to the customer, of what they had paid.
    pub refunded: Money,
    /// What is still owed: `total` less everything collected, which is `paid` plus `refunded`, and never below 0. A refund does not reopen the debt: paid in full and then refunded in full, it reads `paid` 0, `refunded` the total and `balance` 0.
    pub balance: Money,
}

/// A table kept for a customer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservation {
    pub id: String,
    /// Always `table_reservation`.
    pub object: String,
    /// Its number, as the business and the customer read it.
    pub reference: String,
    /// Your own id for it, when your system made it. Use it to address the reservation as `ext:<external_id>`.
    pub external_id: Option<String>,
    pub location_id: String,
    /// `awaiting_deposit` waits for the customer to pay to keep the table, until `expires_at`; `confirmed` keeps it; `seated` arrived; `no_show` did not come; `canceled` will not happen. One of `awaiting_deposit`, `confirmed`, `seated`, `no_show`, `canceled`.
    pub status: String,
    pub customer: TableReservationCustomer,
    pub guests: i64,
    /// A moment in UTC, in ISO 8601.
    pub starts_at: String,
    /// Until when the table is kept for them.
    pub ends_at: String,
    /// The table the team gave them. Null: any that is free when they come.
    pub table: Option<TableReservationTable>,
    /// The part of the room they asked for. Null: any.
    pub area: Option<TableReservationArea>,
    pub notes: Option<String>,
    /// What they pay to keep the table, taken off their bill. Null when nothing was asked.
    pub deposit: Option<TableReservationDeposit>,
    /// The table bill opened when they sat down.
    pub bill_id: Option<String>,
    /// Where it came from: WhatsApp, the panel (`dashboard`) or this API, mostly. One of `whatsapp`, `dashboard`, `counter`, `import`, `api`, `system`.
    pub source: String,
    /// Until when the deposit can be paid.
    pub expires_at: Option<String>,
    pub seated_at: Option<String>,
    pub no_show_at: Option<String>,
    pub canceled_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservationCancel {
    /// Whether the customer is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservationCreate {
    /// Your own id for the reservation. Sending the same one again makes nothing new and answers with the one already made, so a retry is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Who it is for: the customer's `id`, or `ext:` followed by your `external_id`. Create the customer first with `PUT /customers/{id}`.
    pub customer_id: String,
    /// When they come, in ISO 8601: one of the times of `GET /table-availability`.
    pub starts_at: String,
    pub guests: i64,
    /// A table for them, from `GET /tables`. Left out, any that is free when they come.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_id: Option<String>,
    /// The part of the room they asked for, from `areas` of `GET /dining-settings`. Left out, any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area_id: Option<String>,
    /// What they asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Whether the customer is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
    /// For a system the team operates: `true` reserves as the team can, over a full room, outside the hours and past what customers may reserve on their own. Left out, `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_rules: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservationList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<TableReservation>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for TableReservationList {
    type Item = TableReservation;

    fn into_page(self) -> (Vec<TableReservation>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservationSeat {
    /// The table they sit at.
    pub table_id: String,
    /// `true` sits them at a table that is taken, on its bill. Left out, a taken table is refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableReservationUpdate {
    /// When they come now, in ISO 8601.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<i64>,
    /// Another table for them; `null` leaves it for when they come.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub table_id: Option<Option<String>>,
    /// Another part of the room; `null` is any.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub area_id: Option<Option<String>>,
    /// What they asked for; `null` clears it.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub notes: Option<Option<String>>,
    /// Whether a customer whose time changed is told on WhatsApp. Left out, they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
    /// For a system the team operates: `true` reserves as the team can, over a full room, outside the hours and past what customers may reserve on their own. Left out, `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_rules: Option<bool>,
}

/// The event it carries. Read it whole from the events feed by its `id`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookDeliveryEvent {
    pub id: String,
    pub r#type: String,
}

/// One event on its way to one of your endpoints.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookDelivery {
    pub id: String,
    /// Always `webhook_delivery`.
    pub object: String,
    /// The event it carries. Read it whole from the events feed by its `id`.
    pub event: WebhookDeliveryEvent,
    /// `delivered` once your endpoint answered with a 2xx; `pending` while it waits for its first try or for the next one after a failure; `failed` when every try failed and Wonkka gave up. One of `pending`, `delivered`, `failed`.
    pub status: String,
    /// How many times it was sent, the ones you asked for included. Wonkka tries at once and then, while the endpoint does not answer 2xx, after 1, 5 and 30 minutes and 2, 6 and 24 hours; a try you ask for uses none of those up.
    pub attempts: i64,
    /// The HTTP status your endpoint answered the last try with. Null before the first try and when it could not be reached.
    pub response_status: Option<i64>,
    /// Why the last try failed: `timeout` (no answer in 10 seconds), `unreachable`, `http_<status>`, `endpoint_disabled` or `event_gone` (there was nothing left to send). Null when it has not failed.
    pub error: Option<String>,
    /// When it is tried next. Null once it was delivered or given up.
    pub next_attempt_at: Option<String>,
    pub delivered_at: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookDeliveryList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<WebhookDelivery>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for WebhookDeliveryList {
    type Item = WebhookDelivery;

    fn into_page(self) -> (Vec<WebhookDelivery>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// A URL of yours that Wonkka sends the workspace's events to. An endpoint made through the API is switched off when the key or connection that made it is revoked.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookEndpoint {
    pub id: String,
    /// Always `webhook_endpoint`.
    pub object: String,
    pub name: String,
    pub url: String,
    /// The event types it hears about. Empty, for an endpoint made in the panel, is every event except `message.received` and `record.completed`. One of `order.created`, `order.updated`, `order.overdue`, `order_intake.updated`, `product.created`, `product.updated`, `product.deleted`, `product.stock_changed`, `table_bill.opened`, `table_bill.updated`, `table_bill.closed`, `table_reservation.created`, `table_reservation.updated`, `booking.created`, `booking.updated`, `class_session.created`, `class_session.updated`, `enrollment.created`, `enrollment.updated`, `enrollment.waitlist_offered`, `membership.created`, `membership.updated`, `membership.payment_due`, `membership.payment_paid`, `membership.expired`, `membership.plan_change_requested`, `membership.renewal_requested`, `check_in.created`, `work_order.created`, `work_order.updated`, `asset.created`, `asset.updated`, `service.created`, `service.updated`, `professional.created`, `professional.updated`, `block.created`, `block.deleted`, `customer.created`, `customer.updated`, `record.completed`, `conversation.handoff_requested`, `conversation.resolved`, `message.received`, `survey.responded`, `payment.created`, `payment.paid`, `payment.failed`, `payment.expired`, `payment.canceled`, `payment.refunded`, `payment.review_required`, `payment.disputed`, `invoice.issued`, `credit_note.issued`.
    pub events: Vec<String>,
    /// The location it is held to when a key held to one location made it: it then hears only that location's events and workspace-level ones. Null: every location.
    pub location_id: Option<String>,
    /// `active` receives events; `failing` did not answer the last ones and is still tried; `disabled` receives nothing, switched off by you or after failing for days. One of `active`, `failing`, `disabled`.
    pub status: String,
    pub last_delivered_at: Option<String>,
    pub failing_since: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookEndpointCreate {
    /// What you call it.
    pub name: String,
    /// A public `https` address of yours.
    pub url: String,
    /// The event types it hears about. The key must be able to read each one: an event needs the read scope of what it is about, and naming one the key cannot read answers `auth.insufficient_scope`. Empty is every event the key may read, written out in the answer's `events`, except `message.received` and `record.completed`, which have to be named. One of `order.created`, `order.updated`, `order.overdue`, `order_intake.updated`, `product.created`, `product.updated`, `product.deleted`, `product.stock_changed`, `table_bill.opened`, `table_bill.updated`, `table_bill.closed`, `table_reservation.created`, `table_reservation.updated`, `booking.created`, `booking.updated`, `class_session.created`, `class_session.updated`, `enrollment.created`, `enrollment.updated`, `enrollment.waitlist_offered`, `membership.created`, `membership.updated`, `membership.payment_due`, `membership.payment_paid`, `membership.expired`, `membership.plan_change_requested`, `membership.renewal_requested`, `check_in.created`, `work_order.created`, `work_order.updated`, `asset.created`, `asset.updated`, `service.created`, `service.updated`, `professional.created`, `professional.updated`, `block.created`, `block.deleted`, `customer.created`, `customer.updated`, `record.completed`, `conversation.handoff_requested`, `conversation.resolved`, `message.received`, `survey.responded`, `payment.created`, `payment.paid`, `payment.failed`, `payment.expired`, `payment.canceled`, `payment.refunded`, `payment.review_required`, `payment.disputed`, `invoice.issued`, `credit_note.issued`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
}

/// A new webhook endpoint, with its signing secret.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookEndpointCreated {
    pub id: String,
    /// Always `webhook_endpoint`.
    pub object: String,
    pub name: String,
    pub url: String,
    /// The event types it hears about. Empty, for an endpoint made in the panel, is every event except `message.received` and `record.completed`. One of `order.created`, `order.updated`, `order.overdue`, `order_intake.updated`, `product.created`, `product.updated`, `product.deleted`, `product.stock_changed`, `table_bill.opened`, `table_bill.updated`, `table_bill.closed`, `table_reservation.created`, `table_reservation.updated`, `booking.created`, `booking.updated`, `class_session.created`, `class_session.updated`, `enrollment.created`, `enrollment.updated`, `enrollment.waitlist_offered`, `membership.created`, `membership.updated`, `membership.payment_due`, `membership.payment_paid`, `membership.expired`, `membership.plan_change_requested`, `membership.renewal_requested`, `check_in.created`, `work_order.created`, `work_order.updated`, `asset.created`, `asset.updated`, `service.created`, `service.updated`, `professional.created`, `professional.updated`, `block.created`, `block.deleted`, `customer.created`, `customer.updated`, `record.completed`, `conversation.handoff_requested`, `conversation.resolved`, `message.received`, `survey.responded`, `payment.created`, `payment.paid`, `payment.failed`, `payment.expired`, `payment.canceled`, `payment.refunded`, `payment.review_required`, `payment.disputed`, `invoice.issued`, `credit_note.issued`.
    pub events: Vec<String>,
    /// The location it is held to when a key held to one location made it: it then hears only that location's events and workspace-level ones. Null: every location.
    pub location_id: Option<String>,
    /// `active` receives events; `failing` did not answer the last ones and is still tried; `disabled` receives nothing, switched off by you or after failing for days. One of `active`, `failing`, `disabled`.
    pub status: String,
    pub last_delivered_at: Option<String>,
    pub failing_since: Option<String>,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// What signs every event sent to the endpoint. It is shown this once: keep it to check each signature.
    pub secret: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookEndpointDeleted {
    pub id: String,
    /// Always `webhook_endpoint`.
    pub object: String,
    pub deleted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookEndpointList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<WebhookEndpoint>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for WebhookEndpointList {
    type Item = WebhookEndpoint;

    fn into_page(self) -> (Vec<WebhookEndpoint>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookEndpointUpdate {
    /// `false` switches it off; `true` switches it back on with a clean record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The event types it hears about. The key must be able to read each one: an event needs the read scope of what it is about, and naming one the key cannot read answers `auth.insufficient_scope`. Empty is every event the key may read, written out in the answer's `events`, except `message.received` and `record.completed`, which have to be named. One of `order.created`, `order.updated`, `order.overdue`, `order_intake.updated`, `product.created`, `product.updated`, `product.deleted`, `product.stock_changed`, `table_bill.opened`, `table_bill.updated`, `table_bill.closed`, `table_reservation.created`, `table_reservation.updated`, `booking.created`, `booking.updated`, `class_session.created`, `class_session.updated`, `enrollment.created`, `enrollment.updated`, `enrollment.waitlist_offered`, `membership.created`, `membership.updated`, `membership.payment_due`, `membership.payment_paid`, `membership.expired`, `membership.plan_change_requested`, `membership.renewal_requested`, `check_in.created`, `work_order.created`, `work_order.updated`, `asset.created`, `asset.updated`, `service.created`, `service.updated`, `professional.created`, `professional.updated`, `block.created`, `block.deleted`, `customer.created`, `customer.updated`, `record.completed`, `conversation.handoff_requested`, `conversation.resolved`, `message.received`, `survey.responded`, `payment.created`, `payment.paid`, `payment.failed`, `payment.expired`, `payment.canceled`, `payment.refunded`, `payment.review_required`, `payment.disputed`, `invoice.issued`, `credit_note.issued`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
}

/// How an endpoint answered a test event.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebhookTest {
    /// Always `webhook_test`.
    pub object: String,
    /// Whether your endpoint answered with a 2xx.
    pub delivered: bool,
    /// The HTTP status your endpoint answered. Null when it could not be reached in time.
    pub status: Option<i64>,
}

/// The board column it is in.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderStage {
    pub id: String,
    pub name: String,
    /// One of `requested`, `received`, `diagnosis`, `quote`, `in_progress`, `waiting`, `ready`, `delivered`, `canceled`.
    pub kind: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderCustomer {
    pub id: String,
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderAsset {
    pub id: String,
    pub title: String,
    pub kind: String,
}

/// Where its quote stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderQuote {
    /// `draft` before a quote is sent; then `sent`, `partial` while some items wait for an answer, and `answered`. One of `draft`, `sent`, `partial`, `answered`.
    pub status: String,
    /// How many quotes were sent. 0 before the first.
    pub revision: i64,
    pub sent_at: Option<String>,
    pub answered_at: Option<String>,
}

/// Its money. It is collected and invoiced like an order: its payments name it in `pays`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderTotals {
    /// What the customer approved: what is charged.
    pub approved: Money,
    pub pending: Money,
    pub declined: Money,
    pub paid: Money,
    /// What is left to pay of `approved`.
    pub balance: Money,
}

/// What the business does to a customer's asset, from drop-off to pick-up: its stage on the board, its parts and labour, the customer's answers to its quote and what is paid.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrder {
    pub id: String,
    /// Always `work_order`.
    pub object: String,
    pub reference: String,
    pub location_id: String,
    /// `open` until it enters a `delivered` or `canceled` stage. One of `open`, `delivered`, `canceled`.
    pub status: String,
    /// The board column it is in.
    pub stage: WorkOrderStage,
    /// Goes up by one on every stage move. Send it to `POST /work-orders/{id}/move` so a move never overwrites a newer one.
    pub revision: i64,
    pub customer: WorkOrderCustomer,
    pub asset: WorkOrderAsset,
    /// The booking it came with: the drop-off, or the visit to the customer.
    pub booking_id: Option<String>,
    /// The asset's reading at this visit.
    pub reading: Option<i64>,
    /// What the customer said is wrong.
    pub problem: Option<String>,
    pub diagnosis: Option<String>,
    /// When the business promised it would be ready.
    pub promised_at: Option<String>,
    /// Where its quote stands.
    pub quote: WorkOrderQuote,
    pub items: Vec<WorkOrderItem>,
    /// Its money. It is collected and invoiced like an order: its payments name it in `pays`.
    pub totals: WorkOrderTotals,
    pub operation_id: String,
    /// A moment in UTC, in ISO 8601.
    pub created_at: String,
    /// A moment in UTC, in ISO 8601.
    pub updated_at: String,
    /// A moment in UTC, in ISO 8601.
    pub stage_changed_at: String,
    pub delivered_at: Option<String>,
    pub canceled_at: Option<String>,
}

/// An asset the customer brings for the first time: it is created with the work order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderCreateAsset {
    pub kind_id: String,
    /// Its values, by the `id` of each field of its kind. Fields the kind does not have are left out.
    pub values: Value,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub notes: Option<Option<String>>,
}

/// Send `asset_id` or `asset`, one of them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderCreate {
    /// The location it is for. Required only when the workspace has several locations and the API key is not limited to one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// Who brought it: the customer's `id`, or `ext:` followed by your `external_id`.
    pub customer_id: String,
    /// One of the customer's assets. Send it or `asset`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    /// An asset the customer brings for the first time: it is created with the work order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<WorkOrderCreateAsset>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub problem: Option<Option<String>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub reading: Option<Option<i64>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub promised_at: Option<Option<String>>,
    /// The drop-off booking it comes from.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub booking_id: Option<Option<String>>,
}

/// The customer's answers the team heard another way (in person, on a call), by item `id`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderDecisions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approve: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decline: Option<Vec<String>>,
    /// Items to ask about again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending: Option<Vec<String>>,
}

/// A part or labour line.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderItem {
    pub id: String,
    /// A `part` is a product; `labour` is a service. One of `part`, `labour`.
    pub kind: String,
    /// The product or service of the catalog it is, when it is one. A part that counts stock leaves it when the work order is delivered.
    pub product_id: Option<String>,
    pub name: String,
    pub quantity: i64,
    pub unit_price: Money,
    pub total: Money,
    /// The customer's answer. Only `approved` items are charged; one changed after its quote went out is `pending` again. One of `pending`, `approved`, `declined`.
    pub decision: String,
    /// Who answered: the customer on WhatsApp, or the team for them. One of `customer`, `team`.
    pub decided_by: Option<String>,
    pub decided_at: Option<String>,
    /// The quote it was sent in. Null until it is.
    pub quote_revision: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderItemCreate {
    /// One of `part`, `labour`.
    pub kind: String,
    /// The product (a part) or service (labour) of the catalog. Left out or null: a line written freely.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub product_id: Option<Option<String>>,
    pub name: String,
    pub quantity: i64,
    /// In the currency's minor unit.
    pub unit_price: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderItemDelete {
    pub item_id: String,
}

/// The whole line as it should be. Changing its name, quantity or price after its quote went out makes it `pending` again.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderItemUpdate {
    pub item_id: String,
    /// One of `part`, `labour`.
    pub kind: String,
    /// The product (a part) or service (labour) of the catalog. Left out or null: a line written freely.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub product_id: Option<Option<String>>,
    pub name: String,
    pub quantity: i64,
    /// In the currency's minor unit.
    pub unit_price: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<WorkOrder>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for WorkOrderList {
    type Item = WorkOrder;

    fn into_page(self) -> (Vec<WorkOrder>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderMove {
    pub stage_id: String,
    /// The `revision` you read. When the work order moved since, nothing changes and the answer is `work_order.stale`. Left out: it moves whatever happened before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<i64>,
    /// `false` keeps the customer from being told, even when the stage notifies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

/// What was collected. Left out, it is everything the work order still owes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderPaymentAmount {
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderPayment {
    /// How the customer paid. One of `cash`, `bank_transfer`, `card`, `other`.
    pub method: String,
    /// What was collected. Left out, it is everything the work order still owes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<WorkOrderPaymentAmount>,
    /// Your id for the payment. Sending the same one again records nothing new, so a retry is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether the customer gets the receipt on WhatsApp. Left out, the business's own rule decides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_customer: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderStageList {
    /// Always `list`.
    pub object: String,
    pub data: Vec<WorkOrderStage>,
    /// Send it as `cursor` to read the next page. Null on the last page.
    pub next_cursor: Option<String>,
}

impl Page for WorkOrderStageList {
    type Item = WorkOrderStage;

    fn into_page(self) -> (Vec<WorkOrderStage>, Option<String>) {
        (self.data, self.next_cursor)
    }
}

/// A field left out keeps its value and `null` clears it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkOrderUpdate {
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub problem: Option<Option<String>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub diagnosis: Option<Option<String>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub reading: Option<Option<i64>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::nullable"
    )]
    pub promised_at: Option<Option<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeleteProductBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CancelGiftCardBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CancelRecordRequestBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HoldConversationBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReleaseConversationBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResolveConversationBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeleteBlockBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeleteHoursChangeBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResumeMembershipBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CancelPaymentRequestBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CancelLiveChargeBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CloseTableBillBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MarkTableReservationNoShowBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SendWorkOrderQuoteBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeleteWebhookEndpointBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SendTestWebhookBody {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RetryWebhookDeliveryBody {}

/// The query of `locations().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocationsListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
}

/// The query of `products().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub active: Option<bool>,
    pub updated_after: Option<String>,
    pub category_id: Option<String>,
    /// One of `item`, `family`, `bundle`.
    pub kind: Option<String>,
    pub parent_id: Option<String>,
}

/// The query of `products().retrieve`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsRetrieveParams {
    pub location_id: Option<String>,
}

/// The query of `products().sync`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsSyncParams {
    pub location_id: Option<String>,
}

/// The query of `products().delete`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsDeleteParams {
    pub location_id: Option<String>,
}

/// The query of `products().adjust_stock`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsAdjustStockParams {
    pub location_id: Option<String>,
}

/// The query of `products().list_stock_adjustments`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsListStockAdjustmentsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `products().set_availability`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsSetAvailabilityParams {
    pub location_id: Option<String>,
}

/// The query of `products().set_option_answers_availability`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsSetOptionAnswersAvailabilityParams {
    pub location_id: Option<String>,
}

/// The query of `products().sync_options`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsSyncOptionsParams {
    pub location_id: Option<String>,
}

/// The query of `products().list_categories`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsListCategoriesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `discounts().list_promotions`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscountsListPromotionsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `discounts().list_codes`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscountsListCodesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `discounts().create_code`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscountsCreateCodeParams {
    pub location_id: Option<String>,
}

/// The query of `discounts().validate_code`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscountsValidateCodeParams {
    pub location_id: Option<String>,
}

/// The query of `discounts().list_loyalty_programs`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscountsListLoyaltyProgramsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `discounts().retrieve_customer_loyalty`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscountsRetrieveCustomerLoyaltyParams {
    pub location_id: Option<String>,
}

/// The query of `discounts().list_gift_cards`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscountsListGiftCardsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub customer_id: Option<String>,
}

/// The query of `discounts().create_gift_card`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscountsCreateGiftCardParams {
    pub location_id: Option<String>,
}

/// The query of `customers().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CustomersListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub document_number: Option<String>,
    pub external_id: Option<String>,
    pub updated_after: Option<String>,
    pub query: Option<String>,
}

/// The query of `customers().sync`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CustomersSyncParams {
    pub location_id: Option<String>,
}

/// The query of `customers().retrieve_insights`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CustomersRetrieveInsightsParams {
    pub location_id: Option<String>,
}

/// The query of `records().list_types`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecordsListTypesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `records().retrieve_customer_standing`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecordsRetrieveCustomerStandingParams {
    pub location_id: Option<String>,
    pub attendee_name: Option<String>,
}

/// The query of `records().list_customer`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecordsListCustomerParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub record_type_id: Option<String>,
}

/// The query of `records().create_request`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecordsCreateRequestParams {
    pub location_id: Option<String>,
}

/// The query of `conversations().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConversationsListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `open`, `resolved`.
    pub state: Option<String>,
    pub needs_attention: Option<bool>,
    pub unread: Option<bool>,
    pub customer_id: Option<String>,
    pub phone: Option<String>,
    pub label_id: Option<String>,
    pub query: Option<String>,
}

/// The query of `conversations().list_messages`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConversationsListMessagesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
}

/// The query of `surveys().list_responses`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SurveysListResponsesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `service`, `agent`.
    pub kind: Option<String>,
    /// One of `great`, `good`, `poor`, `helpful`, `unhelpful`.
    pub rating: Option<String>,
    pub customer_id: Option<String>,
    pub responded_after: Option<String>,
}

/// The query of `assistant().retrieve_knowledge`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantRetrieveKnowledgeParams {
    pub location_id: Option<String>,
}

/// The query of `assistant().update_knowledge`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantUpdateKnowledgeParams {
    pub location_id: Option<String>,
}

/// The query of `orders().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrdersListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `pending_payment`, `confirmed`, `completed`, `canceled`, `expired`.
    pub status: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
    pub updated_after: Option<String>,
    pub customer_id: Option<String>,
    pub external_id: Option<String>,
}

/// The query of `orders().create`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrdersCreateParams {
    pub location_id: Option<String>,
}

/// The query of `orders().retrieve_delivery_options`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrdersRetrieveDeliveryOptionsParams {
    pub location_id: Option<String>,
    pub date: Option<String>,
    pub zone_id: Option<String>,
}

/// The query of `orders().quote`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrdersQuoteParams {
    pub location_id: Option<String>,
}

/// The query of `orders().retrieve_settings`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrdersRetrieveSettingsParams {
    pub location_id: Option<String>,
}

/// The query of `bookings().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `pending_payment`, `confirmed`, `completed`, `canceled`, `expired`.
    pub status: Option<String>,
    pub starts_after: Option<String>,
    pub starts_before: Option<String>,
    pub updated_after: Option<String>,
    pub customer_id: Option<String>,
    pub professional_id: Option<String>,
    pub service_id: Option<String>,
    /// One of `created_at`, `starts_at`.
    pub sort: Option<String>,
}

/// The query of `bookings().create`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsCreateParams {
    pub location_id: Option<String>,
}

/// The query of `bookings().create_group`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsCreateGroupParams {
    pub location_id: Option<String>,
}

/// The query of `bookings().retrieve_settings`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsRetrieveSettingsParams {
    pub location_id: Option<String>,
}

/// The query of `bookings().list_blocks`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsListBlocksParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub ends_after: Option<String>,
    pub starts_before: Option<String>,
    pub professional_id: Option<String>,
    pub resource_id: Option<String>,
}

/// The query of `bookings().create_block`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsCreateBlockParams {
    pub location_id: Option<String>,
}

/// The query of `bookings().list_hours_changes`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsListHoursChangesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub professional_id: Option<String>,
}

/// The query of `bookings().create_hours_change`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsCreateHoursChangeParams {
    pub location_id: Option<String>,
}

/// The query of `bookings().list_services`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsListServicesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `bookings().sync_services`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsSyncServicesParams {
    pub location_id: Option<String>,
}

/// The query of `bookings().retrieve_service_availability`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsRetrieveServiceAvailabilityParams {
    pub date: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub professional_id: Option<String>,
    pub stay_units: Option<i64>,
    /// One of `day`, `night`, `week`, `half_month`, `month`.
    pub stay_unit: Option<String>,
}

/// The query of `bookings().list_professionals`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookingsListProfessionalsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `classes().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClassesListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `scheduled`, `canceled`.
    pub status: Option<String>,
    pub starts_after: Option<String>,
    pub starts_before: Option<String>,
}

/// The query of `classes().list_services`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClassesListServicesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `classes().list_schedules`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClassesListSchedulesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub service_id: Option<String>,
}

/// The query of `enrollments().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnrollmentsListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub class_session_id: Option<String>,
    /// One of `enrolled`, `waitlisted`, `canceled`.
    pub status: Option<String>,
    pub customer_id: Option<String>,
    pub starts_after: Option<String>,
    pub starts_before: Option<String>,
}

/// The query of `memberships().list_plans`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MembershipsListPlansParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `memberships().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MembershipsListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `active`, `past_due`, `paused`, `canceled`, `expired`.
    pub status: Option<String>,
    pub customer_id: Option<String>,
}

/// The query of `memberships().create`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MembershipsCreateParams {
    pub location_id: Option<String>,
}

/// The query of `memberships().list_coupons`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MembershipsListCouponsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `access().check`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccessCheckParams {
    pub location_id: Option<String>,
}

/// The query of `access().list_check_ins`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccessListCheckInsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub customer_id: Option<String>,
    pub checked_in_after: Option<String>,
    pub checked_in_before: Option<String>,
}

/// The query of `payments().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PaymentsListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `pending`, `pending_review`, `paid`, `refund_processing`, `refunded`, `disputed`, `failed`, `canceled`, `expired`.
    pub status: Option<String>,
    /// One of `cash`, `bank_transfer`, `card`, `other`.
    pub method: Option<String>,
    pub paid_after: Option<String>,
    pub paid_before: Option<String>,
    pub order_id: Option<String>,
    pub booking_id: Option<String>,
    pub enrollment_id: Option<String>,
    pub membership_id: Option<String>,
    pub work_order_id: Option<String>,
    pub table_reservation_id: Option<String>,
    pub customer_id: Option<String>,
}

/// The query of `payments().list_cash_shifts`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PaymentsListCashShiftsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
}

/// The query of `payments().retrieve_cash_shift`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PaymentsRetrieveCashShiftParams {
    pub location_id: Option<String>,
}

/// The query of `payments().list_refunds`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PaymentsListRefundsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub payment_id: Option<String>,
    /// One of `pending`, `completed`, `failed`, `in_review`.
    pub status: Option<String>,
}

/// The query of `payments().list_disputes`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PaymentsListDisputesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub payment_id: Option<String>,
    /// One of `open`, `won`, `lost`.
    pub status: Option<String>,
}

/// The query of `work_orders().list_stages`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkOrdersListStagesParams {
    pub location_id: Option<String>,
}

/// The query of `work_orders().list_asset_kinds`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkOrdersListAssetKindsParams {
    pub location_id: Option<String>,
}

/// The query of `work_orders().list_assets`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkOrdersListAssetsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub customer_id: Option<String>,
    pub kind_id: Option<String>,
    pub updated_after: Option<String>,
}

/// The query of `dining_room().list_tables`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiningRoomListTablesParams {
    pub location_id: Option<String>,
}

/// The query of `dining_room().retrieve_dining_settings`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiningRoomRetrieveDiningSettingsParams {
    pub location_id: Option<String>,
}

/// The query of `dining_room().list_table_bills`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiningRoomListTableBillsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `open`, `closed`.
    pub status: Option<String>,
    pub table_id: Option<String>,
    pub opened_after: Option<String>,
}

/// The query of `dining_room().open_table_bill`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiningRoomOpenTableBillParams {
    pub location_id: Option<String>,
}

/// The query of `dining_room().retrieve_table_availability`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiningRoomRetrieveTableAvailabilityParams {
    pub location_id: Option<String>,
    pub date: String,
    pub guests: i64,
    pub area_id: Option<String>,
}

/// The query of `dining_room().list_table_reservations`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiningRoomListTableReservationsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `awaiting_deposit`, `confirmed`, `seated`, `no_show`, `canceled`.
    pub status: Option<String>,
    pub starts_after: Option<String>,
    pub starts_before: Option<String>,
    pub customer_id: Option<String>,
}

/// The query of `dining_room().create_table_reservation`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiningRoomCreateTableReservationParams {
    pub location_id: Option<String>,
}

/// The query of `work_orders().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkOrdersListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub customer_id: Option<String>,
    pub asset_id: Option<String>,
    pub stage_id: Option<String>,
    /// One of `open`, `delivered`, `canceled`.
    pub status: Option<String>,
    pub updated_after: Option<String>,
}

/// The query of `orders().list_quotes`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrdersListQuotesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    pub customer_id: Option<String>,
    pub created_after: Option<String>,
}

/// The query of `invoices().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InvoicesListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub location_id: Option<String>,
    /// One of `invoice`, `credit_note`.
    pub kind: Option<String>,
    pub payment_id: Option<String>,
    pub customer_id: Option<String>,
}

/// The query of `webhooks().list_endpoints`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebhooksListEndpointsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
}

/// The query of `webhooks().list_deliveries`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebhooksListDeliveriesParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    /// One of `pending`, `delivered`, `failed`.
    pub status: Option<String>,
}

/// The query of `events().list`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EventsListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    /// One of `order.created`, `order.updated`, `order.overdue`, `order_intake.updated`, `product.created`, `product.updated`, `product.deleted`, `product.stock_changed`, `table_bill.opened`, `table_bill.updated`, `table_bill.closed`, `table_reservation.created`, `table_reservation.updated`, `booking.created`, `booking.updated`, `class_session.created`, `class_session.updated`, `enrollment.created`, `enrollment.updated`, `enrollment.waitlist_offered`, `membership.created`, `membership.updated`, `membership.payment_due`, `membership.payment_paid`, `membership.expired`, `membership.plan_change_requested`, `membership.renewal_requested`, `check_in.created`, `work_order.created`, `work_order.updated`, `asset.created`, `asset.updated`, `service.created`, `service.updated`, `professional.created`, `professional.updated`, `block.created`, `block.deleted`, `customer.created`, `customer.updated`, `record.completed`, `conversation.handoff_requested`, `conversation.resolved`, `message.received`, `survey.responded`, `payment.created`, `payment.paid`, `payment.failed`, `payment.expired`, `payment.canceled`, `payment.refunded`, `payment.review_required`, `payment.disputed`, `invoice.issued`, `credit_note.issued`.
    pub r#type: Option<String>,
}

/// `wonkka.account()`.
#[derive(Debug, Clone, Copy)]
pub struct AccountResource<'a>(&'a Wonkka);

impl AccountResource<'_> {
    /// Retrieve the account.
    pub fn retrieve(&self) -> Result<Account, Error> {
        let path = "/account";
        let query = Query::default();
        self.0.send("GET", path, query, NO_BODY)
    }
}

/// `wonkka.locations()`.
#[derive(Debug, Clone, Copy)]
pub struct LocationsResource<'a>(&'a Wonkka);

impl LocationsResource<'_> {
    /// List locations.
    pub fn list(&self, params: &LocationsListParams) -> Result<LocationList, Error> {
        let path = "/locations";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        self.0.send("GET", path, query, NO_BODY)
    }
}

/// `wonkka.products()`.
#[derive(Debug, Clone, Copy)]
pub struct ProductsResource<'a>(&'a Wonkka);

impl ProductsResource<'_> {
    /// List products.
    pub fn list(&self, params: &ProductsListParams) -> Result<ProductList, Error> {
        let path = "/products";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("active", &params.active);
        query.push("updated_after", &params.updated_after);
        query.push("category_id", &params.category_id);
        query.push("kind", &params.kind);
        query.push("parent_id", &params.parent_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a product.
    pub fn retrieve(&self, id: &str, params: &ProductsRetrieveParams) -> Result<Product, Error> {
        let path = format!("/products/{}", segment(id)?);
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Sync products.
    pub fn sync(
        &self,
        body: &ProductSyncRequest,
        params: &ProductsSyncParams,
    ) -> Result<ProductSync, Error> {
        let path = "/products/batch";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Delete a product.
    pub fn delete(
        &self,
        id: &str,
        body: &DeleteProductBody,
        params: &ProductsDeleteParams,
    ) -> Result<ProductDeleted, Error> {
        let path = format!("/products/{}/delete", segment(id)?);
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", &path, query, Some(body))
    }

    /// Adjust a product's stock.
    pub fn adjust_stock(
        &self,
        id: &str,
        body: &ProductStockAdjustRequest,
        params: &ProductsAdjustStockParams,
    ) -> Result<Product, Error> {
        let path = format!("/products/{}/stock", segment(id)?);
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", &path, query, Some(body))
    }

    /// List a product's stock adjustments.
    pub fn list_stock_adjustments(
        &self,
        id: &str,
        params: &ProductsListStockAdjustmentsParams,
    ) -> Result<StockAdjustmentList, Error> {
        let path = format!("/products/{}/stock-adjustments", segment(id)?);
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Mark products as sold out or available.
    pub fn set_availability(
        &self,
        body: &ProductAvailabilityRequest,
        params: &ProductsSetAvailabilityParams,
    ) -> Result<ProductAvailabilityList, Error> {
        let path = "/products/availability";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Mark option answers sold out or back.
    pub fn set_option_answers_availability(
        &self,
        body: &OptionAnswerAvailabilityRequest,
        params: &ProductsSetOptionAnswersAvailabilityParams,
    ) -> Result<OptionAnswerAvailabilityList, Error> {
        let path = "/product-options/availability";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Sync a product's options.
    pub fn sync_options(
        &self,
        id: &str,
        body: &ProductOptionsSyncRequest,
        params: &ProductsSyncOptionsParams,
    ) -> Result<Product, Error> {
        let path = format!("/products/{}/options", segment(id)?);
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("PUT", &path, query, Some(body))
    }

    /// List categories.
    pub fn list_categories(
        &self,
        params: &ProductsListCategoriesParams,
    ) -> Result<CategoryList, Error> {
        let path = "/categories";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }
}

/// `wonkka.discounts()`.
#[derive(Debug, Clone, Copy)]
pub struct DiscountsResource<'a>(&'a Wonkka);

impl DiscountsResource<'_> {
    /// List promotions.
    pub fn list_promotions(
        &self,
        params: &DiscountsListPromotionsParams,
    ) -> Result<PromotionList, Error> {
        let path = "/promotions";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// List discount codes.
    pub fn list_codes(&self, params: &DiscountsListCodesParams) -> Result<DiscountCodeList, Error> {
        let path = "/discount-codes";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Create a discount code.
    pub fn create_code(
        &self,
        body: &DiscountCodeCreate,
        params: &DiscountsCreateCodeParams,
    ) -> Result<DiscountCode, Error> {
        let path = "/discount-codes";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Check a discount code.
    pub fn validate_code(
        &self,
        body: &DiscountCodeValidate,
        params: &DiscountsValidateCodeParams,
    ) -> Result<DiscountCodeValidation, Error> {
        let path = "/discount-codes/validate";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// List loyalty cards.
    pub fn list_loyalty_programs(
        &self,
        params: &DiscountsListLoyaltyProgramsParams,
    ) -> Result<LoyaltyProgramList, Error> {
        let path = "/loyalty-programs";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a customer's loyalty cards.
    pub fn retrieve_customer_loyalty(
        &self,
        id: &str,
        params: &DiscountsRetrieveCustomerLoyaltyParams,
    ) -> Result<CustomerLoyalty, Error> {
        let path = format!("/customers/{}/loyalty", segment(id)?);
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// List gift cards.
    pub fn list_gift_cards(
        &self,
        params: &DiscountsListGiftCardsParams,
    ) -> Result<GiftCardList, Error> {
        let path = "/gift-cards";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("customer_id", &params.customer_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a gift card.
    pub fn retrieve_gift_card(&self, id: &str) -> Result<GiftCard, Error> {
        let path = format!("/gift-cards/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Sell a gift card.
    pub fn create_gift_card(
        &self,
        body: &GiftCardCreate,
        params: &DiscountsCreateGiftCardParams,
    ) -> Result<GiftCard, Error> {
        let path = "/gift-cards";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Cancel a gift card.
    pub fn cancel_gift_card(&self, id: &str, body: &CancelGiftCardBody) -> Result<GiftCard, Error> {
        let path = format!("/gift-cards/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }
}

/// `wonkka.customers()`.
#[derive(Debug, Clone, Copy)]
pub struct CustomersResource<'a>(&'a Wonkka);

impl CustomersResource<'_> {
    /// List customers.
    pub fn list(&self, params: &CustomersListParams) -> Result<CustomerList, Error> {
        let path = "/customers";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("phone", &params.phone);
        query.push("email", &params.email);
        query.push("document_number", &params.document_number);
        query.push("external_id", &params.external_id);
        query.push("updated_after", &params.updated_after);
        query.push("query", &params.query);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a customer.
    pub fn retrieve(&self, id: &str) -> Result<Customer, Error> {
        let path = format!("/customers/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Create or update a customer.
    pub fn sync(
        &self,
        id: &str,
        body: &CustomerWrite,
        params: &CustomersSyncParams,
    ) -> Result<Customer, Error> {
        let path = format!("/customers/{}", segment(id)?);
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("PUT", &path, query, Some(body))
    }

    /// Retrieve a customer's insights.
    pub fn retrieve_insights(
        &self,
        id: &str,
        params: &CustomersRetrieveInsightsParams,
    ) -> Result<CustomerInsights, Error> {
        let path = format!("/customers/{}/insights", segment(id)?);
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Retrieve a customer's notes.
    pub fn retrieve_notes(&self, id: &str) -> Result<CustomerNotes, Error> {
        let path = format!("/customers/{}/notes", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Replace a customer's notes.
    pub fn update_notes(
        &self,
        id: &str,
        body: &CustomerNotesWrite,
    ) -> Result<CustomerNotes, Error> {
        let path = format!("/customers/{}/notes", segment(id)?);
        let query = Query::default();
        self.0.send("PUT", &path, query, Some(body))
    }
}

/// `wonkka.records()`.
#[derive(Debug, Clone, Copy)]
pub struct RecordsResource<'a>(&'a Wonkka);

impl RecordsResource<'_> {
    /// List record types.
    pub fn list_types(&self, params: &RecordsListTypesParams) -> Result<RecordTypeList, Error> {
        let path = "/record-types";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve how a customer stands with their records.
    pub fn retrieve_customer_standing(
        &self,
        id: &str,
        params: &RecordsRetrieveCustomerStandingParams,
    ) -> Result<CustomerRecordStanding, Error> {
        let path = format!("/customers/{}/record-standing", segment(id)?);
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        query.push("attendee_name", &params.attendee_name);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// List a customer's records.
    pub fn list_customer(
        &self,
        id: &str,
        params: &RecordsListCustomerParams,
    ) -> Result<CustomerRecordList, Error> {
        let path = format!("/customers/{}/records", segment(id)?);
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("record_type_id", &params.record_type_id);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Ask a customer for a record.
    pub fn create_request(
        &self,
        body: &RecordRequestCreate,
        params: &RecordsCreateRequestParams,
    ) -> Result<RecordRequest, Error> {
        let path = "/record-requests";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Cancel a record request.
    pub fn cancel_request(
        &self,
        id: &str,
        body: &CancelRecordRequestBody,
    ) -> Result<RecordRequest, Error> {
        let path = format!("/record-requests/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }
}

/// `wonkka.conversations()`.
#[derive(Debug, Clone, Copy)]
pub struct ConversationsResource<'a>(&'a Wonkka);

impl ConversationsResource<'_> {
    /// List conversations.
    pub fn list(&self, params: &ConversationsListParams) -> Result<ConversationList, Error> {
        let path = "/conversations";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("state", &params.state);
        query.push("needs_attention", &params.needs_attention);
        query.push("unread", &params.unread);
        query.push("customer_id", &params.customer_id);
        query.push("phone", &params.phone);
        query.push("label_id", &params.label_id);
        query.push("query", &params.query);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a conversation.
    pub fn retrieve(&self, id: &str) -> Result<Conversation, Error> {
        let path = format!("/conversations/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// List a conversation's messages.
    pub fn list_messages(
        &self,
        id: &str,
        params: &ConversationsListMessagesParams,
    ) -> Result<MessageList, Error> {
        let path = format!("/conversations/{}/messages", segment(id)?);
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Send a message.
    pub fn send_message(&self, id: &str, body: &MessageSend) -> Result<Message, Error> {
        let path = format!("/conversations/{}/messages", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Take a conversation.
    pub fn hold(&self, id: &str, body: &HoldConversationBody) -> Result<Conversation, Error> {
        let path = format!("/conversations/{}/hold", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Give a conversation back.
    pub fn release(&self, id: &str, body: &ReleaseConversationBody) -> Result<Conversation, Error> {
        let path = format!("/conversations/{}/release", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Resolve a conversation.
    pub fn resolve(&self, id: &str, body: &ResolveConversationBody) -> Result<Conversation, Error> {
        let path = format!("/conversations/{}/resolve", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }
}

/// `wonkka.surveys()`.
#[derive(Debug, Clone, Copy)]
pub struct SurveysResource<'a>(&'a Wonkka);

impl SurveysResource<'_> {
    /// List survey responses.
    pub fn list_responses(
        &self,
        params: &SurveysListResponsesParams,
    ) -> Result<SurveyResponseList, Error> {
        let path = "/survey-responses";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("kind", &params.kind);
        query.push("rating", &params.rating);
        query.push("customer_id", &params.customer_id);
        query.push("responded_after", &params.responded_after);
        self.0.send("GET", path, query, NO_BODY)
    }
}

/// `wonkka.assistant()`.
#[derive(Debug, Clone, Copy)]
pub struct AssistantResource<'a>(&'a Wonkka);

impl AssistantResource<'_> {
    /// Retrieve the assistant's knowledge.
    pub fn retrieve_knowledge(
        &self,
        params: &AssistantRetrieveKnowledgeParams,
    ) -> Result<AssistantKnowledge, Error> {
        let path = "/assistant/knowledge";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Update the assistant's knowledge.
    pub fn update_knowledge(
        &self,
        body: &AssistantKnowledgeWrite,
        params: &AssistantUpdateKnowledgeParams,
    ) -> Result<AssistantKnowledge, Error> {
        let path = "/assistant/knowledge";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("PUT", path, query, Some(body))
    }
}

/// `wonkka.orders()`.
#[derive(Debug, Clone, Copy)]
pub struct OrdersResource<'a>(&'a Wonkka);

impl OrdersResource<'_> {
    /// List orders.
    pub fn list(&self, params: &OrdersListParams) -> Result<OrderList, Error> {
        let path = "/orders";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("status", &params.status);
        query.push("created_after", &params.created_after);
        query.push("created_before", &params.created_before);
        query.push("updated_after", &params.updated_after);
        query.push("customer_id", &params.customer_id);
        query.push("external_id", &params.external_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve an order.
    pub fn retrieve(&self, id: &str) -> Result<Order, Error> {
        let path = format!("/orders/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Create an order.
    pub fn create(&self, body: &OrderCreate, params: &OrdersCreateParams) -> Result<Order, Error> {
        let path = "/orders";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Retrieve delivery options.
    pub fn retrieve_delivery_options(
        &self,
        params: &OrdersRetrieveDeliveryOptionsParams,
    ) -> Result<DeliveryOptions, Error> {
        let path = "/delivery-options";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        query.push("date", &params.date);
        query.push("zone_id", &params.zone_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Move an order forward.
    pub fn progress(&self, id: &str, body: &OrderProgress) -> Result<Order, Error> {
        let path = format!("/orders/{}/progress", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Cancel an order.
    pub fn cancel(&self, id: &str, body: &OrderCancel) -> Result<Order, Error> {
        let path = format!("/orders/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Change an order.
    pub fn update(&self, id: &str, body: &OrderUpdate) -> Result<OrderChange, Error> {
        let path = format!("/orders/{}", segment(id)?);
        let query = Query::default();
        self.0.send("PUT", &path, query, Some(body))
    }

    /// Record a payment collected elsewhere.
    pub fn record_payment(&self, id: &str, body: &OrderPayment) -> Result<Order, Error> {
        let path = format!("/orders/{}/payments", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Quote an order.
    pub fn quote(
        &self,
        body: &OrderCreate,
        params: &OrdersQuoteParams,
    ) -> Result<OrderQuote, Error> {
        let path = "/orders/quote";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Retrieve order settings.
    pub fn retrieve_settings(
        &self,
        params: &OrdersRetrieveSettingsParams,
    ) -> Result<OrderSettings, Error> {
        let path = "/order-settings";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Reschedule an order.
    pub fn reschedule(&self, id: &str, body: &OrderReschedule) -> Result<Order, Error> {
        let path = format!("/orders/{}/reschedule", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Announce a delay.
    pub fn delay(&self, id: &str, body: &OrderDelay) -> Result<Order, Error> {
        let path = format!("/orders/{}/delay", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// List quotes.
    pub fn list_quotes(&self, params: &OrdersListQuotesParams) -> Result<QuoteList, Error> {
        let path = "/quotes";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("customer_id", &params.customer_id);
        query.push("created_after", &params.created_after);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a quote.
    pub fn retrieve_quote(&self, id: &str) -> Result<Quote, Error> {
        let path = format!("/quotes/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }
}

/// `wonkka.bookings()`.
#[derive(Debug, Clone, Copy)]
pub struct BookingsResource<'a>(&'a Wonkka);

impl BookingsResource<'_> {
    /// List bookings.
    pub fn list(&self, params: &BookingsListParams) -> Result<BookingList, Error> {
        let path = "/bookings";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("status", &params.status);
        query.push("starts_after", &params.starts_after);
        query.push("starts_before", &params.starts_before);
        query.push("updated_after", &params.updated_after);
        query.push("customer_id", &params.customer_id);
        query.push("professional_id", &params.professional_id);
        query.push("service_id", &params.service_id);
        query.push("sort", &params.sort);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a booking.
    pub fn retrieve(&self, id: &str) -> Result<Booking, Error> {
        let path = format!("/bookings/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Create a booking.
    pub fn create(
        &self,
        body: &BookingCreate,
        params: &BookingsCreateParams,
    ) -> Result<Booking, Error> {
        let path = "/bookings";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Cancel a booking.
    pub fn cancel(&self, id: &str, body: &BookingCancel) -> Result<Booking, Error> {
        let path = format!("/bookings/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Create several bookings.
    pub fn create_group(
        &self,
        body: &BookingGroupCreate,
        params: &BookingsCreateGroupParams,
    ) -> Result<BookingGroup, Error> {
        let path = "/booking-groups";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Preview repeating a booking.
    pub fn preview_repeat(
        &self,
        id: &str,
        body: &BookingRepeatPreviewCreate,
    ) -> Result<BookingRepeatPreview, Error> {
        let path = format!("/bookings/{}/repeat/preview", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Repeat a booking.
    pub fn repeat(&self, id: &str, body: &BookingRepeatCreate) -> Result<BookingRepeat, Error> {
        let path = format!("/bookings/{}/repeat", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Reschedule a booking.
    pub fn reschedule(&self, id: &str, body: &BookingReschedule) -> Result<Booking, Error> {
        let path = format!("/bookings/{}/reschedule", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Retrieve how long a rental can be kept.
    pub fn retrieve_rental_extension(&self, id: &str) -> Result<RentalExtension, Error> {
        let path = format!("/bookings/{}/extension", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Extend a rental.
    pub fn extend_rental(&self, id: &str, body: &RentalExtend) -> Result<Booking, Error> {
        let path = format!("/bookings/{}/extend", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Mark a booking's attendance.
    pub fn mark_attendance(&self, id: &str, body: &BookingAttendance) -> Result<Booking, Error> {
        let path = format!("/bookings/{}/attendance", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Retrieve the booking rules.
    pub fn retrieve_settings(
        &self,
        params: &BookingsRetrieveSettingsParams,
    ) -> Result<BookingSettings, Error> {
        let path = "/booking-settings";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// List blocks.
    pub fn list_blocks(&self, params: &BookingsListBlocksParams) -> Result<BlockList, Error> {
        let path = "/blocks";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("ends_after", &params.ends_after);
        query.push("starts_before", &params.starts_before);
        query.push("professional_id", &params.professional_id);
        query.push("resource_id", &params.resource_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Create a block.
    pub fn create_block(
        &self,
        body: &BlockCreate,
        params: &BookingsCreateBlockParams,
    ) -> Result<Block, Error> {
        let path = "/blocks";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Delete a block.
    pub fn delete_block(&self, id: &str, body: &DeleteBlockBody) -> Result<BlockDeleted, Error> {
        let path = format!("/blocks/{}/delete", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// List hours changes.
    pub fn list_hours_changes(
        &self,
        params: &BookingsListHoursChangesParams,
    ) -> Result<HoursChangeList, Error> {
        let path = "/hours-changes";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("professional_id", &params.professional_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Create an hours change.
    pub fn create_hours_change(
        &self,
        body: &HoursChangeCreate,
        params: &BookingsCreateHoursChangeParams,
    ) -> Result<HoursChange, Error> {
        let path = "/hours-changes";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Delete an hours change.
    pub fn delete_hours_change(
        &self,
        id: &str,
        body: &DeleteHoursChangeBody,
    ) -> Result<HoursChangeDeleted, Error> {
        let path = format!("/hours-changes/{}/delete", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// List services.
    pub fn list_services(&self, params: &BookingsListServicesParams) -> Result<ServiceList, Error> {
        let path = "/services";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a service.
    pub fn retrieve_service(&self, id: &str) -> Result<Service, Error> {
        let path = format!("/services/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Sync services.
    pub fn sync_services(
        &self,
        body: &ServiceSyncRequest,
        params: &BookingsSyncServicesParams,
    ) -> Result<ServiceSync, Error> {
        let path = "/services/batch";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Retrieve a service's free times.
    pub fn retrieve_service_availability(
        &self,
        id: &str,
        params: &BookingsRetrieveServiceAvailabilityParams,
    ) -> Result<Availability, Error> {
        let path = format!("/services/{}/availability", segment(id)?);
        let mut query = Query::default();
        query.push("date", &params.date);
        query.push("date_from", &params.date_from);
        query.push("date_to", &params.date_to);
        query.push("professional_id", &params.professional_id);
        query.push("stay_units", &params.stay_units);
        query.push("stay_unit", &params.stay_unit);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// List professionals.
    pub fn list_professionals(
        &self,
        params: &BookingsListProfessionalsParams,
    ) -> Result<ProfessionalList, Error> {
        let path = "/professionals";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a professional.
    pub fn retrieve_professional(&self, id: &str) -> Result<Professional, Error> {
        let path = format!("/professionals/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Record a booking's payment collected elsewhere.
    pub fn record_payment(&self, id: &str, body: &BookingPayment) -> Result<Booking, Error> {
        let path = format!("/bookings/{}/payments", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }
}

/// `wonkka.classes()`.
#[derive(Debug, Clone, Copy)]
pub struct ClassesResource<'a>(&'a Wonkka);

impl ClassesResource<'_> {
    /// List classes.
    pub fn list(&self, params: &ClassesListParams) -> Result<ClassList, Error> {
        let path = "/classes";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("status", &params.status);
        query.push("starts_after", &params.starts_after);
        query.push("starts_before", &params.starts_before);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a class.
    pub fn retrieve(&self, id: &str) -> Result<ClassSession, Error> {
        let path = format!("/classes/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Cancel a class.
    pub fn cancel(&self, id: &str, body: &ClassCancel) -> Result<ClassSession, Error> {
        let path = format!("/classes/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// List class services.
    pub fn list_services(
        &self,
        params: &ClassesListServicesParams,
    ) -> Result<ClassServiceList, Error> {
        let path = "/class-services";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// List class schedules.
    pub fn list_schedules(
        &self,
        params: &ClassesListSchedulesParams,
    ) -> Result<ClassScheduleList, Error> {
        let path = "/class-schedules";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("service_id", &params.service_id);
        self.0.send("GET", path, query, NO_BODY)
    }
}

/// `wonkka.enrollments()`.
#[derive(Debug, Clone, Copy)]
pub struct EnrollmentsResource<'a>(&'a Wonkka);

impl EnrollmentsResource<'_> {
    /// List enrollments.
    pub fn list(&self, params: &EnrollmentsListParams) -> Result<EnrollmentList, Error> {
        let path = "/enrollments";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("class_session_id", &params.class_session_id);
        query.push("status", &params.status);
        query.push("customer_id", &params.customer_id);
        query.push("starts_after", &params.starts_after);
        query.push("starts_before", &params.starts_before);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve an enrollment.
    pub fn retrieve(&self, id: &str) -> Result<Enrollment, Error> {
        let path = format!("/enrollments/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Create an enrollment.
    pub fn create(&self, body: &EnrollmentCreate) -> Result<Enrollment, Error> {
        let path = "/enrollments";
        let query = Query::default();
        self.0.send("POST", path, query, Some(body))
    }

    /// Cancel an enrollment.
    pub fn cancel(&self, id: &str, body: &EnrollmentCancel) -> Result<Enrollment, Error> {
        let path = format!("/enrollments/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Mark attendance.
    pub fn mark_attendance(
        &self,
        id: &str,
        body: &EnrollmentAttendance,
    ) -> Result<Enrollment, Error> {
        let path = format!("/enrollments/{}/attendance", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Move an enrollment.
    pub fn r#move(&self, id: &str, body: &EnrollmentMove) -> Result<Enrollment, Error> {
        let path = format!("/enrollments/{}/move", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Record an enrollment's payment collected elsewhere.
    pub fn record_payment(&self, id: &str, body: &EnrollmentPayment) -> Result<Enrollment, Error> {
        let path = format!("/enrollments/{}/payments", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }
}

/// `wonkka.memberships()`.
#[derive(Debug, Clone, Copy)]
pub struct MembershipsResource<'a>(&'a Wonkka);

impl MembershipsResource<'_> {
    /// List membership plans.
    pub fn list_plans(
        &self,
        params: &MembershipsListPlansParams,
    ) -> Result<MembershipPlanList, Error> {
        let path = "/membership-plans";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// List memberships.
    pub fn list(&self, params: &MembershipsListParams) -> Result<MembershipList, Error> {
        let path = "/memberships";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("status", &params.status);
        query.push("customer_id", &params.customer_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a membership.
    pub fn retrieve(&self, id: &str) -> Result<Membership, Error> {
        let path = format!("/memberships/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Create a membership.
    pub fn create(
        &self,
        body: &MembershipCreate,
        params: &MembershipsCreateParams,
    ) -> Result<Membership, Error> {
        let path = "/memberships";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Cancel a membership.
    pub fn cancel(&self, id: &str, body: &MembershipCancel) -> Result<Membership, Error> {
        let path = format!("/memberships/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Pause a membership.
    pub fn pause(&self, id: &str, body: &MembershipPause) -> Result<Membership, Error> {
        let path = format!("/memberships/{}/pause", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Resume a membership.
    pub fn resume(&self, id: &str, body: &ResumeMembershipBody) -> Result<Membership, Error> {
        let path = format!("/memberships/{}/resume", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Renew a membership.
    pub fn renew(&self, id: &str, body: &MembershipRenew) -> Result<Membership, Error> {
        let path = format!("/memberships/{}/renew", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Set a member's schedule.
    pub fn set_schedule(&self, id: &str, body: &MembershipSchedule) -> Result<Membership, Error> {
        let path = format!("/memberships/{}/schedule", segment(id)?);
        let query = Query::default();
        self.0.send("PUT", &path, query, Some(body))
    }

    /// Set the uses of a benefit.
    pub fn adjust_benefit(
        &self,
        id: &str,
        body: &MembershipBenefitAdjust,
    ) -> Result<Membership, Error> {
        let path = format!("/memberships/{}/benefit-usage", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// List membership coupons.
    pub fn list_coupons(
        &self,
        params: &MembershipsListCouponsParams,
    ) -> Result<MembershipCouponList, Error> {
        let path = "/membership-coupons";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a member's coupon.
    pub fn retrieve_coupon(&self, id: &str) -> Result<MembershipCouponState, Error> {
        let path = format!("/memberships/{}/coupon", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Preview a member's coupon.
    pub fn preview_coupon(
        &self,
        id: &str,
        body: &MembershipCouponPreviewRequest,
    ) -> Result<MembershipCouponPreview, Error> {
        let path = format!("/memberships/{}/coupon/preview", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Set a member's coupon.
    pub fn set_coupon(
        &self,
        id: &str,
        body: &MembershipCouponSet,
    ) -> Result<MembershipCouponState, Error> {
        let path = format!("/memberships/{}/coupon", segment(id)?);
        let query = Query::default();
        self.0.send("PUT", &path, query, Some(body))
    }
}

/// `wonkka.access()`.
#[derive(Debug, Clone, Copy)]
pub struct AccessResource<'a>(&'a Wonkka);

impl AccessResource<'_> {
    /// Check access.
    pub fn check(
        &self,
        body: &AccessCheckCreate,
        params: &AccessCheckParams,
    ) -> Result<AccessCheck, Error> {
        let path = "/access-checks";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Create a check-in.
    pub fn create_check_in(&self, body: &CheckInCreate) -> Result<CheckIn, Error> {
        let path = "/check-ins";
        let query = Query::default();
        self.0.send("POST", path, query, Some(body))
    }

    /// List check-ins.
    pub fn list_check_ins(&self, params: &AccessListCheckInsParams) -> Result<CheckInList, Error> {
        let path = "/check-ins";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("customer_id", &params.customer_id);
        query.push("checked_in_after", &params.checked_in_after);
        query.push("checked_in_before", &params.checked_in_before);
        self.0.send("GET", path, query, NO_BODY)
    }
}

/// `wonkka.payments()`.
#[derive(Debug, Clone, Copy)]
pub struct PaymentsResource<'a>(&'a Wonkka);

impl PaymentsResource<'_> {
    /// List payments.
    pub fn list(&self, params: &PaymentsListParams) -> Result<PaymentList, Error> {
        let path = "/payments";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("status", &params.status);
        query.push("method", &params.method);
        query.push("paid_after", &params.paid_after);
        query.push("paid_before", &params.paid_before);
        query.push("order_id", &params.order_id);
        query.push("booking_id", &params.booking_id);
        query.push("enrollment_id", &params.enrollment_id);
        query.push("membership_id", &params.membership_id);
        query.push("work_order_id", &params.work_order_id);
        query.push("table_reservation_id", &params.table_reservation_id);
        query.push("customer_id", &params.customer_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a payment.
    pub fn retrieve(&self, id: &str) -> Result<Payment, Error> {
        let path = format!("/payments/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Ask a customer to pay.
    pub fn create_request(&self, body: &PaymentRequest) -> Result<Payment, Error> {
        let path = "/payment-requests";
        let query = Query::default();
        self.0.send("POST", path, query, Some(body))
    }

    /// Annul a recorded payment.
    pub fn void(&self, id: &str, body: &PaymentVoid) -> Result<Payment, Error> {
        let path = format!("/payments/{}/void", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Confirm a transfer.
    pub fn confirm(&self, id: &str, body: &PaymentConfirm) -> Result<Payment, Error> {
        let path = format!("/payments/{}/confirm", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Reject a reported transfer.
    pub fn reject(&self, id: &str, body: &PaymentReject) -> Result<Payment, Error> {
        let path = format!("/payments/{}/reject", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Close a payment link.
    pub fn cancel_request(
        &self,
        id: &str,
        body: &CancelPaymentRequestBody,
    ) -> Result<Payment, Error> {
        let path = format!("/payment-requests/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Charge while the buyer waits.
    pub fn start_live_charge(&self, body: &LiveChargeCreate) -> Result<LiveCharge, Error> {
        let path = "/live-charges";
        let query = Query::default();
        self.0.send("POST", path, query, Some(body))
    }

    /// Retrieve a live charge.
    pub fn retrieve_live_charge(&self, id: &str) -> Result<LiveCharge, Error> {
        let path = format!("/live-charges/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Call off a live charge.
    pub fn cancel_live_charge(
        &self,
        id: &str,
        body: &CancelLiveChargeBody,
    ) -> Result<LiveCharge, Error> {
        let path = format!("/live-charges/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Refund a payment.
    pub fn refund(&self, id: &str, body: &RefundCreate) -> Result<Refund, Error> {
        let path = format!("/payments/{}/refunds", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// List till shifts.
    pub fn list_cash_shifts(
        &self,
        params: &PaymentsListCashShiftsParams,
    ) -> Result<CashShiftList, Error> {
        let path = "/cash-shifts";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a till shift.
    pub fn retrieve_cash_shift(
        &self,
        id: &str,
        params: &PaymentsRetrieveCashShiftParams,
    ) -> Result<CashShiftDetail, Error> {
        let path = format!("/cash-shifts/{}", segment(id)?);
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// List refunds.
    pub fn list_refunds(&self, params: &PaymentsListRefundsParams) -> Result<RefundList, Error> {
        let path = "/refunds";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("payment_id", &params.payment_id);
        query.push("status", &params.status);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a refund.
    pub fn retrieve_refund(&self, id: &str) -> Result<Refund, Error> {
        let path = format!("/refunds/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// List disputes.
    pub fn list_disputes(&self, params: &PaymentsListDisputesParams) -> Result<DisputeList, Error> {
        let path = "/disputes";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("payment_id", &params.payment_id);
        query.push("status", &params.status);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a dispute.
    pub fn retrieve_dispute(&self, id: &str) -> Result<Dispute, Error> {
        let path = format!("/disputes/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }
}

/// `wonkka.work_orders()`.
#[derive(Debug, Clone, Copy)]
pub struct WorkOrdersResource<'a>(&'a Wonkka);

impl WorkOrdersResource<'_> {
    /// List work order stages.
    pub fn list_stages(
        &self,
        params: &WorkOrdersListStagesParams,
    ) -> Result<WorkOrderStageList, Error> {
        let path = "/work-order-stages";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// List asset kinds.
    pub fn list_asset_kinds(
        &self,
        params: &WorkOrdersListAssetKindsParams,
    ) -> Result<AssetKindList, Error> {
        let path = "/asset-kinds";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// List assets.
    pub fn list_assets(&self, params: &WorkOrdersListAssetsParams) -> Result<AssetList, Error> {
        let path = "/assets";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("customer_id", &params.customer_id);
        query.push("kind_id", &params.kind_id);
        query.push("updated_after", &params.updated_after);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve an asset.
    pub fn retrieve_asset(&self, id: &str) -> Result<Asset, Error> {
        let path = format!("/assets/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Create an asset.
    pub fn create_asset(&self, body: &AssetCreate) -> Result<Asset, Error> {
        let path = "/assets";
        let query = Query::default();
        self.0.send("POST", path, query, Some(body))
    }

    /// Update an asset.
    pub fn update_asset(&self, id: &str, body: &AssetUpdate) -> Result<Asset, Error> {
        let path = format!("/assets/{}", segment(id)?);
        let query = Query::default();
        self.0.send("PUT", &path, query, Some(body))
    }

    /// List work orders.
    pub fn list(&self, params: &WorkOrdersListParams) -> Result<WorkOrderList, Error> {
        let path = "/work-orders";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("customer_id", &params.customer_id);
        query.push("asset_id", &params.asset_id);
        query.push("stage_id", &params.stage_id);
        query.push("status", &params.status);
        query.push("updated_after", &params.updated_after);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a work order.
    pub fn retrieve(&self, id: &str) -> Result<WorkOrder, Error> {
        let path = format!("/work-orders/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Create a work order.
    pub fn create(&self, body: &WorkOrderCreate) -> Result<WorkOrder, Error> {
        let path = "/work-orders";
        let query = Query::default();
        self.0.send("POST", path, query, Some(body))
    }

    /// Update a work order.
    pub fn update(&self, id: &str, body: &WorkOrderUpdate) -> Result<WorkOrder, Error> {
        let path = format!("/work-orders/{}", segment(id)?);
        let query = Query::default();
        self.0.send("PUT", &path, query, Some(body))
    }

    /// Add an item to a work order.
    pub fn add_item(&self, id: &str, body: &WorkOrderItemCreate) -> Result<WorkOrder, Error> {
        let path = format!("/work-orders/{}/items", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Update a work order item.
    pub fn update_item(&self, id: &str, body: &WorkOrderItemUpdate) -> Result<WorkOrder, Error> {
        let path = format!("/work-orders/{}/items/update", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Delete a work order item.
    pub fn delete_item(&self, id: &str, body: &WorkOrderItemDelete) -> Result<WorkOrder, Error> {
        let path = format!("/work-orders/{}/items/delete", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Send a work order's quote.
    pub fn send_quote(&self, id: &str, body: &SendWorkOrderQuoteBody) -> Result<WorkOrder, Error> {
        let path = format!("/work-orders/{}/quote", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Record answers to a work order's items.
    pub fn decide_items(&self, id: &str, body: &WorkOrderDecisions) -> Result<WorkOrder, Error> {
        let path = format!("/work-orders/{}/decisions", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Move a work order to another stage.
    pub fn r#move(&self, id: &str, body: &WorkOrderMove) -> Result<WorkOrder, Error> {
        let path = format!("/work-orders/{}/move", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Record a work order's payment collected elsewhere.
    pub fn record_payment(&self, id: &str, body: &WorkOrderPayment) -> Result<WorkOrder, Error> {
        let path = format!("/work-orders/{}/payments", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }
}

/// `wonkka.dining_room()`.
#[derive(Debug, Clone, Copy)]
pub struct DiningRoomResource<'a>(&'a Wonkka);

impl DiningRoomResource<'_> {
    /// List tables.
    pub fn list_tables(
        &self,
        params: &DiningRoomListTablesParams,
    ) -> Result<DiningTableList, Error> {
        let path = "/tables";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve the dining room's settings.
    pub fn retrieve_dining_settings(
        &self,
        params: &DiningRoomRetrieveDiningSettingsParams,
    ) -> Result<DiningSettings, Error> {
        let path = "/dining-settings";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// List table bills.
    pub fn list_table_bills(
        &self,
        params: &DiningRoomListTableBillsParams,
    ) -> Result<TableBillList, Error> {
        let path = "/table-bills";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("status", &params.status);
        query.push("table_id", &params.table_id);
        query.push("opened_after", &params.opened_after);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a table bill.
    pub fn retrieve_table_bill(&self, id: &str) -> Result<TableBill, Error> {
        let path = format!("/table-bills/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Open a table's bill.
    pub fn open_table_bill(
        &self,
        body: &TableBillCreate,
        params: &DiningRoomOpenTableBillParams,
    ) -> Result<TableBill, Error> {
        let path = "/table-bills";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Update a table bill.
    pub fn update_table_bill(&self, id: &str, body: &TableBillUpdate) -> Result<TableBill, Error> {
        let path = format!("/table-bills/{}", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Order for a table.
    pub fn create_table_bill_order(&self, id: &str, body: &TableBillOrder) -> Result<Order, Error> {
        let path = format!("/table-bills/{}/orders", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Move a bill to another table.
    pub fn move_table_bill(&self, id: &str, body: &TableBillMove) -> Result<TableBill, Error> {
        let path = format!("/table-bills/{}/move", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Record a table's payment.
    pub fn record_table_bill_payment(
        &self,
        id: &str,
        body: &TableBillPayment,
    ) -> Result<TableBill, Error> {
        let path = format!("/table-bills/{}/payments", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Close a table's bill.
    pub fn close_table_bill(
        &self,
        id: &str,
        body: &CloseTableBillBody,
    ) -> Result<TableBill, Error> {
        let path = format!("/table-bills/{}/close", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Retrieve the free times for a table.
    pub fn retrieve_table_availability(
        &self,
        params: &DiningRoomRetrieveTableAvailabilityParams,
    ) -> Result<TableAvailability, Error> {
        let path = "/table-availability";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        query.push("date", &params.date);
        query.push("guests", &params.guests);
        query.push("area_id", &params.area_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// List table reservations.
    pub fn list_table_reservations(
        &self,
        params: &DiningRoomListTableReservationsParams,
    ) -> Result<TableReservationList, Error> {
        let path = "/table-reservations";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("status", &params.status);
        query.push("starts_after", &params.starts_after);
        query.push("starts_before", &params.starts_before);
        query.push("customer_id", &params.customer_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve a table reservation.
    pub fn retrieve_table_reservation(&self, id: &str) -> Result<TableReservation, Error> {
        let path = format!("/table-reservations/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Reserve a table.
    pub fn create_table_reservation(
        &self,
        body: &TableReservationCreate,
        params: &DiningRoomCreateTableReservationParams,
    ) -> Result<TableReservation, Error> {
        let path = "/table-reservations";
        let mut query = Query::default();
        query.push("location_id", &params.location_id);
        self.0.send("POST", path, query, Some(body))
    }

    /// Update a table reservation.
    pub fn update_table_reservation(
        &self,
        id: &str,
        body: &TableReservationUpdate,
    ) -> Result<TableReservation, Error> {
        let path = format!("/table-reservations/{}", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Cancel a table reservation.
    pub fn cancel_table_reservation(
        &self,
        id: &str,
        body: &TableReservationCancel,
    ) -> Result<TableReservation, Error> {
        let path = format!("/table-reservations/{}/cancel", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Seat a table reservation.
    pub fn seat_table_reservation(
        &self,
        id: &str,
        body: &TableReservationSeat,
    ) -> Result<TableReservation, Error> {
        let path = format!("/table-reservations/{}/seat", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Mark a table reservation as a no-show.
    pub fn mark_table_reservation_no_show(
        &self,
        id: &str,
        body: &MarkTableReservationNoShowBody,
    ) -> Result<TableReservation, Error> {
        let path = format!("/table-reservations/{}/no-show", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }
}

/// `wonkka.invoices()`.
#[derive(Debug, Clone, Copy)]
pub struct InvoicesResource<'a>(&'a Wonkka);

impl InvoicesResource<'_> {
    /// List invoices.
    pub fn list(&self, params: &InvoicesListParams) -> Result<InvoiceList, Error> {
        let path = "/invoices";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("location_id", &params.location_id);
        query.push("kind", &params.kind);
        query.push("payment_id", &params.payment_id);
        query.push("customer_id", &params.customer_id);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Retrieve an invoice.
    pub fn retrieve(&self, id: &str) -> Result<Invoice, Error> {
        let path = format!("/invoices/{}", segment(id)?);
        let query = Query::default();
        self.0.send("GET", &path, query, NO_BODY)
    }
}

/// `wonkka.webhooks()`.
#[derive(Debug, Clone, Copy)]
pub struct WebhooksResource<'a>(&'a Wonkka);

impl WebhooksResource<'_> {
    /// List webhook endpoints.
    pub fn list_endpoints(
        &self,
        params: &WebhooksListEndpointsParams,
    ) -> Result<WebhookEndpointList, Error> {
        let path = "/webhook-endpoints";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        self.0.send("GET", path, query, NO_BODY)
    }

    /// Create a webhook endpoint.
    pub fn create_endpoint(
        &self,
        body: &WebhookEndpointCreate,
    ) -> Result<WebhookEndpointCreated, Error> {
        let path = "/webhook-endpoints";
        let query = Query::default();
        self.0.send("POST", path, query, Some(body))
    }

    /// Update a webhook endpoint.
    pub fn update_endpoint(
        &self,
        id: &str,
        body: &WebhookEndpointUpdate,
    ) -> Result<WebhookEndpoint, Error> {
        let path = format!("/webhook-endpoints/{}", segment(id)?);
        let query = Query::default();
        self.0.send("PUT", &path, query, Some(body))
    }

    /// Delete a webhook endpoint.
    pub fn delete_endpoint(
        &self,
        id: &str,
        body: &DeleteWebhookEndpointBody,
    ) -> Result<WebhookEndpointDeleted, Error> {
        let path = format!("/webhook-endpoints/{}/delete", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// Send a test event.
    pub fn send_test(&self, id: &str, body: &SendTestWebhookBody) -> Result<WebhookTest, Error> {
        let path = format!("/webhook-endpoints/{}/test", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }

    /// List an endpoint's deliveries.
    pub fn list_deliveries(
        &self,
        id: &str,
        params: &WebhooksListDeliveriesParams,
    ) -> Result<WebhookDeliveryList, Error> {
        let path = format!("/webhook-endpoints/{}/deliveries", segment(id)?);
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("status", &params.status);
        self.0.send("GET", &path, query, NO_BODY)
    }

    /// Send a delivery again.
    pub fn retry_delivery(
        &self,
        id: &str,
        body: &RetryWebhookDeliveryBody,
    ) -> Result<WebhookDelivery, Error> {
        let path = format!("/webhook-deliveries/{}/retry", segment(id)?);
        let query = Query::default();
        self.0.send("POST", &path, query, Some(body))
    }
}

/// `wonkka.events()`.
#[derive(Debug, Clone, Copy)]
pub struct EventsResource<'a>(&'a Wonkka);

impl EventsResource<'_> {
    /// List events.
    pub fn list(&self, params: &EventsListParams) -> Result<EventList, Error> {
        let path = "/events";
        let mut query = Query::default();
        query.push("limit", &params.limit);
        query.push("cursor", &params.cursor);
        query.push("type", &params.r#type);
        self.0.send("GET", path, query, NO_BODY)
    }
}

impl Wonkka {
    /// Retrieve the account.
    pub fn account(&self) -> AccountResource<'_> {
        AccountResource(self)
    }

    /// List locations.
    pub fn locations(&self) -> LocationsResource<'_> {
        LocationsResource(self)
    }

    /// List products. Retrieve a product. Sync products. Delete a product. Adjust a product's stock. List a product's stock adjustments. Mark products as sold out or available. Mark option answers sold out or back. Sync a product's options. List categories.
    pub fn products(&self) -> ProductsResource<'_> {
        ProductsResource(self)
    }

    /// List promotions. List discount codes. Create a discount code. Check a discount code. List loyalty cards. Retrieve a customer's loyalty cards. List gift cards. Retrieve a gift card. Sell a gift card. Cancel a gift card.
    pub fn discounts(&self) -> DiscountsResource<'_> {
        DiscountsResource(self)
    }

    /// List customers. Retrieve a customer. Create or update a customer. Retrieve a customer's insights. Retrieve a customer's notes. Replace a customer's notes.
    pub fn customers(&self) -> CustomersResource<'_> {
        CustomersResource(self)
    }

    /// List record types. Retrieve how a customer stands with their records. List a customer's records. Ask a customer for a record. Cancel a record request.
    pub fn records(&self) -> RecordsResource<'_> {
        RecordsResource(self)
    }

    /// List conversations. Retrieve a conversation. List a conversation's messages. Send a message. Take a conversation. Give a conversation back. Resolve a conversation.
    pub fn conversations(&self) -> ConversationsResource<'_> {
        ConversationsResource(self)
    }

    /// List survey responses.
    pub fn surveys(&self) -> SurveysResource<'_> {
        SurveysResource(self)
    }

    /// Retrieve the assistant's knowledge. Update the assistant's knowledge.
    pub fn assistant(&self) -> AssistantResource<'_> {
        AssistantResource(self)
    }

    /// List orders. Retrieve an order. Create an order. Retrieve delivery options. Move an order forward. Cancel an order. Change an order. Record a payment collected elsewhere. Quote an order. Retrieve order settings. Reschedule an order. Announce a delay. List quotes. Retrieve a quote.
    pub fn orders(&self) -> OrdersResource<'_> {
        OrdersResource(self)
    }

    /// List bookings. Retrieve a booking. Create a booking. Cancel a booking. Create several bookings. Preview repeating a booking. Repeat a booking. Reschedule a booking. Retrieve how long a rental can be kept. Extend a rental. Mark a booking's attendance. Retrieve the booking rules. List blocks. Create a block. Delete a block. List hours changes. Create an hours change. Delete an hours change. List services. Retrieve a service. Sync services. Retrieve a service's free times. List professionals. Retrieve a professional. Record a booking's payment collected elsewhere.
    pub fn bookings(&self) -> BookingsResource<'_> {
        BookingsResource(self)
    }

    /// List classes. Retrieve a class. Cancel a class. List class services. List class schedules.
    pub fn classes(&self) -> ClassesResource<'_> {
        ClassesResource(self)
    }

    /// List enrollments. Retrieve an enrollment. Create an enrollment. Cancel an enrollment. Mark attendance. Move an enrollment. Record an enrollment's payment collected elsewhere.
    pub fn enrollments(&self) -> EnrollmentsResource<'_> {
        EnrollmentsResource(self)
    }

    /// List membership plans. List memberships. Retrieve a membership. Create a membership. Cancel a membership. Pause a membership. Resume a membership. Renew a membership. Set a member's schedule. Set the uses of a benefit. List membership coupons. Retrieve a member's coupon. Preview a member's coupon. Set a member's coupon.
    pub fn memberships(&self) -> MembershipsResource<'_> {
        MembershipsResource(self)
    }

    /// Check access. Create a check-in. List check-ins.
    pub fn access(&self) -> AccessResource<'_> {
        AccessResource(self)
    }

    /// List payments. Retrieve a payment. Ask a customer to pay. Annul a recorded payment. Confirm a transfer. Reject a reported transfer. Close a payment link. Charge while the buyer waits. Retrieve a live charge. Call off a live charge. Refund a payment. List till shifts. Retrieve a till shift. List refunds. Retrieve a refund. List disputes. Retrieve a dispute.
    pub fn payments(&self) -> PaymentsResource<'_> {
        PaymentsResource(self)
    }

    /// List work order stages. List asset kinds. List assets. Retrieve an asset. Create an asset. Update an asset. List work orders. Retrieve a work order. Create a work order. Update a work order. Add an item to a work order. Update a work order item. Delete a work order item. Send a work order's quote. Record answers to a work order's items. Move a work order to another stage. Record a work order's payment collected elsewhere.
    pub fn work_orders(&self) -> WorkOrdersResource<'_> {
        WorkOrdersResource(self)
    }

    /// List tables. Retrieve the dining room's settings. List table bills. Retrieve a table bill. Open a table's bill. Update a table bill. Order for a table. Move a bill to another table. Record a table's payment. Close a table's bill. Retrieve the free times for a table. List table reservations. Retrieve a table reservation. Reserve a table. Update a table reservation. Cancel a table reservation. Seat a table reservation. Mark a table reservation as a no-show.
    pub fn dining_room(&self) -> DiningRoomResource<'_> {
        DiningRoomResource(self)
    }

    /// List invoices. Retrieve an invoice.
    pub fn invoices(&self) -> InvoicesResource<'_> {
        InvoicesResource(self)
    }

    /// List webhook endpoints. Create a webhook endpoint. Update a webhook endpoint. Delete a webhook endpoint. Send a test event. List an endpoint's deliveries. Send a delivery again.
    pub fn webhooks(&self) -> WebhooksResource<'_> {
        WebhooksResource(self)
    }

    /// List events.
    pub fn events(&self) -> EventsResource<'_> {
        EventsResource(self)
    }
}
