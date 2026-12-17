pub use crate::prelude::*;

/// A file attached to the invoice. Provide the file as a URL in `furl` or as base64 content in `fContent`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PayInSessionInvoiceAttachment {
    /// The file type, such as `pdf`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ftype: Option<String>,
    /// The file name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// A description of the file.
    #[serde(rename = "fileDescriptor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_descriptor: Option<String>,
    /// A URL where the file can be downloaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub furl: Option<String>,
    /// The file's content, base64-encoded. Up to about 1.5 MB per file.
    #[serde(rename = "fContent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub f_content: Option<String>,
}

impl PayInSessionInvoiceAttachment {
    pub fn builder() -> PayInSessionInvoiceAttachmentBuilder {
        <PayInSessionInvoiceAttachmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionInvoiceAttachmentBuilder {
    ftype: Option<String>,
    filename: Option<String>,
    file_descriptor: Option<String>,
    furl: Option<String>,
    f_content: Option<String>,
}

impl PayInSessionInvoiceAttachmentBuilder {
    pub fn ftype(mut self, value: impl Into<String>) -> Self {
        self.ftype = Some(value.into());
        self
    }

    pub fn filename(mut self, value: impl Into<String>) -> Self {
        self.filename = Some(value.into());
        self
    }

    pub fn file_descriptor(mut self, value: impl Into<String>) -> Self {
        self.file_descriptor = Some(value.into());
        self
    }

    pub fn furl(mut self, value: impl Into<String>) -> Self {
        self.furl = Some(value.into());
        self
    }

    pub fn f_content(mut self, value: impl Into<String>) -> Self {
        self.f_content = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionInvoiceAttachment`].
    pub fn build(self) -> Result<PayInSessionInvoiceAttachment, BuildError> {
        Ok(PayInSessionInvoiceAttachment {
            ftype: self.ftype,
            filename: self.filename,
            file_descriptor: self.file_descriptor,
            furl: self.furl,
            f_content: self.f_content,
        })
    }
}
