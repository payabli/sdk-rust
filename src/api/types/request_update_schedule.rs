pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RequestUpdateSchedule {
    /// Object describing an invoice linked to the subscription. Replaces the subscription's existing invoice data entirely. Send `null` to remove it, or leave it out to keep the current invoice data. See [Update a subscription](/guides/pay-in-developer-subscriptions-manage#update-a-subscription) for details.
    #[serde(rename = "invoiceData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_data: Option<BillData>,
    /// Object describing details of the payment. For Regular subscriptions, skip a payment by setting `totalAmount` to 0; payments pause until you update it to a non-zero value, and `serviceFee` must also be 0 when `totalAmount` is 0. For BalanceDriven subscriptions, any `totalAmount` you send is accepted but ignored at run time. Each run charges the payor's live balance, and a zero balance is skipped.
    #[serde(rename = "paymentDetails")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_details: Option<PaymentDetail>,
    /// Object describing the schedule for subscription
    #[serde(rename = "scheduleDetails")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule_details: Option<ScheduleDetail>,
    /// Send `true` to pause the subscription. No payments are processed while it's paused.
    ///
    /// Any update that doesn't send `setPause: true` resumes a paused subscription, including an update that only changes the payment method. When you resume a subscription without `scheduleDetails` and its `NextDate` is today or earlier, Payabli moves `NextDate` forward by whole cycles until it's after today (UTC). The skipped cycles aren't charged. Each one reduces `LeftCycles`, and `EndDate` doesn't change. If no cycle is left before `EndDate`, the request fails with `400 Bad Request` and the subscription stays paused. The `responseData.explanation` is `Subscription has no remaining cycles. Send scheduleDetails with a new schedule to resume it.`
    #[serde(rename = "setPause")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set_pause: Option<SetPause>,
}

impl RequestUpdateSchedule {
    pub fn builder() -> RequestUpdateScheduleBuilder {
        <RequestUpdateScheduleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RequestUpdateScheduleBuilder {
    invoice_data: Option<BillData>,
    payment_details: Option<PaymentDetail>,
    schedule_details: Option<ScheduleDetail>,
    set_pause: Option<SetPause>,
}

impl RequestUpdateScheduleBuilder {
    pub fn invoice_data(mut self, value: BillData) -> Self {
        self.invoice_data = Some(value);
        self
    }

    pub fn payment_details(mut self, value: PaymentDetail) -> Self {
        self.payment_details = Some(value);
        self
    }

    pub fn schedule_details(mut self, value: ScheduleDetail) -> Self {
        self.schedule_details = Some(value);
        self
    }

    pub fn set_pause(mut self, value: SetPause) -> Self {
        self.set_pause = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RequestUpdateSchedule`].
    pub fn build(self) -> Result<RequestUpdateSchedule, BuildError> {
        Ok(RequestUpdateSchedule {
            invoice_data: self.invoice_data,
            payment_details: self.payment_details,
            schedule_details: self.schedule_details,
            set_pause: self.set_pause,
        })
    }
}
