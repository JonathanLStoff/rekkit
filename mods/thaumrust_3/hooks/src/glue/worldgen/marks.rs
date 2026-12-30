use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::AttachmentError;

pub struct Left(Mutex<Vec<(String, [i32; 2])>>);

pub struct Arrived<T> {
    pub new: bool,
    pub mark: Option<T>,
}

impl Left {
    pub const fn new() -> Self {
        Left(Mutex::new(Vec::new()))
    }

    fn chunks(&self) -> MutexGuard<'_, Vec<(String, [i32; 2])>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn arrived<T>(
        &self,
        dimension: &str,
        chunk: [i32; 2],
        new: bool,
        read: Result<Option<T>, AttachmentError>,
    ) -> Result<Option<Arrived<T>>, AttachmentError> {
        let new = self.forget(dimension, chunk) || new;
        match read {
            Ok(mark) => Ok(Some(Arrived { new, mark })),
            Err(error) if is_gone(&error) => {
                if new {
                    self.remember(dimension, chunk);
                }
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    pub fn remember(&self, dimension: &str, chunk: [i32; 2]) {
        self.forget(dimension, chunk);
        self.chunks().push((dimension.to_string(), chunk));
    }

    fn forget(&self, dimension: &str, chunk: [i32; 2]) -> bool {
        let mut chunks = self.chunks();
        let before = chunks.len();
        chunks.retain(|(at, one)| at != dimension || *one != chunk);
        chunks.len() < before
    }

    pub fn clear(&self) {
        self.chunks().clear();
    }
}

pub fn is_gone(error: &AttachmentError) -> bool {
    matches!(error, AttachmentError::MissingHolder)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";

    fn load(
        left: &Left,
        dimension: &str,
        new: bool,
        read: Result<Option<bool>, AttachmentError>,
    ) -> Option<(bool, Option<bool>)> {
        let arrived = left.arrived(dimension, [1, 2], new, read);
        let arrived = arrived.unwrap_or_else(|error| panic!("logged: {error:?}"));
        arrived.map(|arrived| (arrived.new, arrived.mark))
    }

    fn gone() -> Result<Option<bool>, AttachmentError> {
        Err(AttachmentError::MissingHolder)
    }

    #[test]
    fn a_chunk_that_is_gone_is_no_error_and_is_still_new_when_it_returns() {
        let left = Left::new();
        assert_eq!(load(&left, OVERWORLD, true, gone()), None);

        assert_eq!(load(&left, OVERWORLD, false, gone()), None);
        let nether = load(&left, "minecraft:the_nether", false, Ok(None));
        assert_eq!(nether, Some((false, None)));
        let back = load(&left, OVERWORLD, false, Ok(None));
        assert_eq!(back, Some((true, None)));

        let again = load(&left, OVERWORLD, false, Ok(Some(true)));
        assert_eq!(again, Some((false, Some(true))));
    }

    #[test]
    fn an_old_chunk_that_is_gone_does_not_become_new() {
        let left = Left::new();
        assert_eq!(load(&left, OVERWORLD, false, gone()), None);
        let back = load(&left, OVERWORLD, false, Ok(None));
        assert_eq!(back, Some((false, None)));
    }

    #[test]
    fn a_mark_that_cannot_be_read_is_an_error() {
        let read: Result<Option<bool>, _> = Err(AttachmentError::Decode);
        let arrived = Left::new().arrived(OVERWORLD, [0, 0], true, read);
        assert!(matches!(arrived, Err(AttachmentError::Decode)));
    }
}
