pub use crate::prelude::*;

/// The recurring payment schedule. Required for `autopay`, and not allowed
/// for other operations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PayInSessionAutopay {
    /// How often the recurring payment runs.
    pub frequency: PayInSessionAutopayFrequency,
    /// The date of the first payment, in `YYYY-MM-DD` format. Must be tomorrow or later, in UTC.
    #[serde(rename = "startDate")]
    #[serde(default)]
    pub start_date: NaiveDate,
    /// The date of the last payment, in `YYYY-MM-DD` format. Must be after
    /// `startDate`. Required unless `untilCancel` is `true`, and not allowed
    /// when it is.
    #[serde(rename = "endDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<NaiveDate>,
    /// When `true`, the recurring payment runs until it's canceled. Defaults to `false`.
    #[serde(rename = "untilCancel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until_cancel: Option<bool>,
}

impl PayInSessionAutopay {
    pub fn builder() -> PayInSessionAutopayBuilder {
        <PayInSessionAutopayBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionAutopayBuilder {
    frequency: Option<PayInSessionAutopayFrequency>,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
    until_cancel: Option<bool>,
}

impl PayInSessionAutopayBuilder {
    pub fn frequency(mut self, value: PayInSessionAutopayFrequency) -> Self {
        self.frequency = Some(value);
        self
    }

    pub fn start_date(mut self, value: NaiveDate) -> Self {
        self.start_date = Some(value);
        self
    }

    pub fn end_date(mut self, value: NaiveDate) -> Self {
        self.end_date = Some(value);
        self
    }

    pub fn until_cancel(mut self, value: bool) -> Self {
        self.until_cancel = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionAutopay`].
    /// This method will fail if any of the following fields are not set:
    /// - [`frequency`](PayInSessionAutopayBuilder::frequency)
    /// - [`start_date`](PayInSessionAutopayBuilder::start_date)
    pub fn build(self) -> Result<PayInSessionAutopay, BuildError> {
        Ok(PayInSessionAutopay {
            frequency: self
                .frequency
                .ok_or_else(|| BuildError::missing_field("frequency"))?,
            start_date: self
                .start_date
                .ok_or_else(|| BuildError::missing_field("start_date"))?,
            end_date: self.end_date,
            until_cancel: self.until_cancel,
        })
    }
}
