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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_every_variant_to_its_error_code() {
        let cases = [
            (AppError::Validation("name is required".to_string()), ErrorCode::Validation),
            (AppError::NotFound("workflow 1 not found".to_string()), ErrorCode::NotFound),
            (AppError::Db("sqlite failure".to_string()), ErrorCode::Db),
            (AppError::Conflict("duplicate name".to_string()), ErrorCode::Conflict),
            (AppError::Internal("unexpected".to_string()), ErrorCode::Internal),
        ];
        for (error, expected_code) in cases {
            let dto = to_error_dto(error);
            assert_eq!(dto.code, expected_code);
        }
    }

    #[test]
    fn preserves_the_error_message() {
        let dto = to_error_dto(AppError::Validation("topic is required".to_string()));
        assert_eq!(dto.message, "topic is required");
    }

    #[test]
    fn serializes_to_the_ipc_error_shape() {
        let dto = to_error_dto(AppError::Db("disk i/o".to_string()));
        let json = serde_json::to_string(&dto).expect("error dto must serialize");
        assert_eq!(json, r#"{"code":"DB","message":"disk i/o"}"#);
    }
}
