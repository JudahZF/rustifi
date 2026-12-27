use serde::{Deserialize, Serialize};

/// Kind of point of sale transaction.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum PosTransactionType {
    Sale,
    Refund,
}

/// A point of sale transaction to overlay on camera footage.
///
/// Body for `POST /pos/cameras/{id}/transactions`.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PosTransaction {
    #[serde(rename = "type")]
    pub transaction_type: PosTransactionType,
    /// Your transaction ID (1-255 characters), unique per camera.
    ///
    /// Protect uses it to drop repeats, but only within a short in-memory
    /// window: a retry after that, or after a restart, may create a duplicate.
    pub external_id: String,
    /// Total amount, zero or more.
    pub amount: f64,
    /// Uppercase ISO 4217 currency code, e.g. `USD`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Purchased items, at most 200.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_items: Option<Vec<PosLineItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<PosLocation>,
    /// Payment method names, at most 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_types: Option<Vec<String>>,
    /// Transaction time in epoch milliseconds.
    ///
    /// Must be within the last 24 hours and at most 5 minutes ahead of the
    /// console's clock.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

impl PosTransaction {
    pub fn new(
        transaction_type: PosTransactionType,
        external_id: impl Into<String>,
        amount: f64,
    ) -> Self {
        Self {
            transaction_type,
            external_id: external_id.into(),
            amount,
            currency: None,
            line_items: None,
            location: None,
            payment_types: None,
            timestamp: None,
        }
    }

    /// Set the uppercase ISO 4217 currency code, e.g. `USD`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    /// Set the purchased items (at most 200).
    #[must_use]
    pub fn line_items(mut self, line_items: Vec<PosLineItem>) -> Self {
        self.line_items = Some(line_items);
        self
    }

    /// Set the location or register.
    #[must_use]
    pub fn location(mut self, location: PosLocation) -> Self {
        self.location = Some(location);
        self
    }

    /// Set the payment method names (at most 20).
    #[must_use]
    pub fn payment_types(mut self, payment_types: Vec<String>) -> Self {
        self.payment_types = Some(payment_types);
        self
    }

    /// Set the transaction time in epoch milliseconds.
    #[must_use]
    pub fn timestamp(mut self, timestamp_millis: i64) -> Self {
        self.timestamp = Some(timestamp_millis);
        self
    }
}

/// An item in a [`PosTransaction`].
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PosLineItem {
    /// 1-255 characters.
    pub title: String,
    /// At least 1.
    pub quantity: u32,
}

impl PosLineItem {
    pub fn new(title: impl Into<String>, quantity: u32) -> Self {
        Self {
            title: title.into(),
            quantity,
        }
    }
}

/// The location or register of a [`PosTransaction`].
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PosLocation {
    /// 1-255 characters.
    pub id: String,
    /// Human-readable name, 1-255 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl PosLocation {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: None,
        }
    }

    /// Set the human-readable name.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// Result of ingesting a [`PosTransaction`].
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PosTransactionResult {
    /// `false` if this `external_id` was already ingested; `event_id` is then
    /// the existing event.
    pub created: bool,
    #[serde(default)]
    pub event_id: Option<String>,
}
