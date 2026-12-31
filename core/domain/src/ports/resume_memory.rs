use crate::{LibraryError, QueueSnapshot, ResumePoint};

/// Where the listening was left on this device, kept between launches.
pub trait ResumeMemory {
    /// None until something was heard.
    fn remembered_resume_point(&self) -> Result<Option<ResumePoint>, LibraryError>;
    fn remember_resume_point(&mut self, point: &ResumePoint) -> Result<(), LibraryError>;
    /// None until something was queued.
    fn remembered_queue(&self) -> Result<Option<QueueSnapshot>, LibraryError>;
    fn remember_queue(&mut self, queue: &QueueSnapshot) -> Result<(), LibraryError>;
}
