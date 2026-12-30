use crate::application::error::{AppError, ErrorDto, ErrorCode};

pub fn to_error_dto(error: AppError) -> ErrorDto {
    let code = match &error {
        AppError::Validation(_) => ErrorCode::Validation,
        AppError::NotFound(_) => ErrorCode::NotFound,
        AppError::Db(_) => ErrorCode::Db,
        AppError::Conflict(_) => ErrorCode::Conflict,
        AppError::Internal(_) => ErrorCode::Internal,
    };
    ErrorDto {
        code,
        message: error.to_string(),
    }
}
