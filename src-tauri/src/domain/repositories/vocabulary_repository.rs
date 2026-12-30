use crate::domain::entities::VocabularyItem;
use crate::errors::AppResult;

/// Domain contract for managing saved vocabulary items tied to movies.
pub trait VocabularyRepository: Send + Sync {
    fn insert(&self, item: &VocabularyItem) -> AppResult<()>;
    fn find_by_movie_id(&self, movie_id: &str) -> AppResult<Vec<VocabularyItem>>;
    fn delete_by_id(&self, id: &str) -> AppResult<bool>;
}
