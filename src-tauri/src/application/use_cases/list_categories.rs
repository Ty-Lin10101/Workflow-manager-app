use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::CategoryReader;
use crate::domain::entities::Category;

pub struct ListCategories {
    reader: Arc<dyn CategoryReader>,
}

impl ListCategories {
    pub fn new(reader: Arc<dyn CategoryReader>) -> Self {
        Self { reader }
    }

    pub fn handle(&self) -> Result<Vec<Category>, AppError> {
        self.reader.list_categories()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::mocks::MockCategoryRepo;

    fn category(id: i64, name: &str) -> Category {
        Category {
            id,
            name: name.to_string(),
        }
    }

    #[test]
    fn handle_returns_seeded_categories_ordered_by_id() {
        let mock = Arc::new(MockCategoryRepo::new());
        mock.seed(category(3, "Deep Work")).unwrap();
        mock.seed(category(1, "General")).unwrap();
        mock.seed(category(2, "Urgent")).unwrap();
        let use_case = ListCategories::new(mock.clone());
        let listed = use_case.handle().unwrap();
        assert_eq!(
            listed.iter().map(|c| c.id).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
    }

    #[test]
    fn handle_returns_empty_list_when_none_seeded() {
        let mock = Arc::new(MockCategoryRepo::new());
        let use_case = ListCategories::new(mock.clone());
        assert_eq!(use_case.handle().unwrap(), Vec::new());
    }
}
