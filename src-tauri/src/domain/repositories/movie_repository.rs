use crate::domain::entities::Movie;
use crate::errors::AppResult;

/// Domain contract for persisting and querying local movie metadata.
pub trait MovieRepository: Send + Sync {
    fn insert(&self, movie: &Movie) -> AppResult<()>;
    fn find_by_id(&self, id: &str) -> AppResult<Option<Movie>>;
    fn list_all(&self) -> AppResult<Vec<Movie>>;
    fn delete_by_id(&self, id: &str) -> AppResult<bool>;
}
