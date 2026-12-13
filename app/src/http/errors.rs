//! Toda resposta de erro como _Problem Details_ (RFC 9457).
//!
//! [`register`] troca o corpo de qualquer 4xx ou 5xx, inclusive os do próprio
//! framework (404, 405, panic). `detail` só sai de erros do Mandacaru e da
//! validação: a mensagem de um erro desconhecido pode expor o que não deve.

use laravel::{
    errors::Errors,
    http::{IntoResponse, Json, Response, StatusCode},
    validation::InvalidInput,
};
use mandacaru_contracts::v1::errors::{
    ABOUT_BLANK, FieldError, MEDIA_TYPE, ProblemDetails, problem_type,
};
use shared_kernel::{ApplicationError, DomainError};
use uuid::Uuid;

/// Liga o formato de erro na aplicação.
pub fn register(errors: &mut Errors) {
    errors.respond(|response, error, _request| {
        let status = error
            .downcast_ref::<ApplicationError>()
            .map_or_else(|| response.status(), status_of);
        if !status.is_client_error() && !status.is_server_error() {
            return response;
        }
        let problem = describe(
            status,
            error.downcast_ref::<ApplicationError>(),
            error.downcast_ref::<InvalidInput>(),
        );
        if status.is_server_error() {
            tracing::error!(instance = %problem.instance, "falha na requisição");
        }
        into_response(status, &problem, &response)
    });
}

/// Erro de caso de uso como erro HTTP, já com o status certo.
///
/// Handlers usam isto em vez de `?` direto: assim uma recusa esperada não é
/// registrada como falha do servidor.
pub fn reject(error: ApplicationError) -> laravel::Error {
    laravel::Error::new(status_of(&error), error)
}

fn status_of(error: &ApplicationError) -> StatusCode {
    match error {
        ApplicationError::Validation(_) | ApplicationError::Domain(_) => {
            StatusCode::UNPROCESSABLE_ENTITY
        }
        ApplicationError::NotFound(_) => StatusCode::NOT_FOUND,
        ApplicationError::Forbidden { .. } | ApplicationError::ModuleDisabled(_) => {
            StatusCode::FORBIDDEN
        }
        ApplicationError::Concurrency
        | ApplicationError::NotOwner { .. }
        | ApplicationError::Frozen => StatusCode::CONFLICT,
        ApplicationError::Infrastructure(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

fn describe(
    status: StatusCode,
    error: Option<&ApplicationError>,
    input: Option<&InvalidInput>,
) -> ProblemDetails {
    let mut problem = ProblemDetails {
        kind: ABOUT_BLANK.to_owned(),
        // Em `about:blank`, o título é a frase padrão do status.
        title: status.canonical_reason().unwrap_or("Error").to_owned(),
        status: status.as_u16(),
        detail: None,
        instance: Uuid::now_v7().urn().to_string(),
        errors: Vec::new(),
        owner: None,
    };

    if let Some(input) = input {
        set_type(
            &mut problem,
            problem_type::VALIDATION_FAILED,
            "Entrada inválida",
        );
        problem.errors = input
            .errors()
            .iter()
            .flat_map(|(field, messages)| {
                messages.iter().map(|message| field_error(field, message))
            })
            .collect();
        return problem;
    }

    // Numa falha do servidor, o motivo fica no log, não na resposta.
    let Some(error) = error.filter(|_| !status.is_server_error()) else {
        return problem;
    };
    problem.detail = Some(error.to_string());

    match error {
        ApplicationError::Validation(failures) => {
            set_type(
                &mut problem,
                problem_type::VALIDATION_FAILED,
                "Entrada inválida",
            );
            problem.detail = None;
            problem.errors = failures
                .0
                .iter()
                .map(|failure| field_error(&failure.field, &failure.message))
                .collect();
        }
        ApplicationError::Domain(DomainError::InvalidValue { field, reason }) => {
            set_type(
                &mut problem,
                problem_type::VALIDATION_FAILED,
                "Entrada inválida",
            );
            problem.errors = vec![field_error(field, reason)];
        }
        ApplicationError::Domain(_) => {
            set_type(
                &mut problem,
                problem_type::RULE_VIOLATION,
                "Regra de negócio violada",
            );
        }
        ApplicationError::ModuleDisabled(_) => {
            set_type(
                &mut problem,
                problem_type::MODULE_DISABLED,
                "Módulo desligado",
            );
        }
        ApplicationError::Concurrency => {
            set_type(
                &mut problem,
                problem_type::CONCURRENCY_CONFLICT,
                "Conflito de concorrência",
            );
        }
        ApplicationError::NotOwner { owner } => {
            set_type(&mut problem, problem_type::NOT_OWNER, "Outro nó é o dono");
            problem.owner = Some(owner.to_string());
        }
        ApplicationError::Frozen => {
            set_type(
                &mut problem,
                problem_type::TENANT_FROZEN,
                "Tenant congelado",
            );
        }
        ApplicationError::NotFound(_)
        | ApplicationError::Forbidden { .. }
        | ApplicationError::Infrastructure(_) => {}
    }
    problem
}

fn set_type(problem: &mut ProblemDetails, kind: &str, title: &str) {
    problem.kind = kind.to_owned();
    problem.title = title.to_owned();
}

/// `itens.0.quantidade` vira `#/itens/0/quantidade` (RFC 6901).
fn field_error(field: &str, message: &str) -> FieldError {
    let pointer =
        field
            .split('.')
            .filter(|part| !part.is_empty())
            .fold("#".to_owned(), |pointer, part| {
                let part = part.replace('~', "~0").replace('/', "~1");
                format!("{pointer}/{part}")
            });
    FieldError {
        detail: message.to_owned(),
        pointer,
    }
}

/// Monta a resposta, mantendo os cabeçalhos da original (`Allow`,
/// `Retry-After`…). Erros nunca vão para cache.
fn into_response(status: StatusCode, problem: &ProblemDetails, original: &Response) -> Response {
    let mut response = Response::new((status, Json(problem).into_response()));
    for (name, value) in original.headers() {
        if name != "content-type" && name != "content-length" {
            response.headers_mut().append(name.clone(), value.clone());
        }
    }
    response
        .with_header("content-type", MEDIA_TYPE)
        .with_header("cache-control", "no-store")
}

#[cfg(test)]
mod tests {
    use shared_kernel::{NodeId, ValidationFailures};

    use super::*;

    fn problem(error: &ApplicationError) -> ProblemDetails {
        describe(status_of(error), Some(error), None)
    }

    #[test]
    fn validation_points_to_each_field() {
        let failures = ValidationFailures::single("itens.0.quantidade", "deve ser positiva");
        let problem = problem(&failures.into());

        assert_eq!(problem.status, 422);
        assert_eq!(problem.kind, problem_type::VALIDATION_FAILED);
        assert_eq!(problem.errors[0].pointer, "#/itens/0/quantidade");
        assert!(problem.instance.starts_with("urn:uuid:"));
    }

    #[test]
    fn status_alone_uses_about_blank() {
        let problem = problem(&ApplicationError::NotFound("produto"));

        assert_eq!(problem.kind, ABOUT_BLANK);
        assert_eq!(problem.title, "Not Found");
        assert_eq!(problem.detail.as_deref(), Some("produto não encontrado"));
    }

    #[test]
    fn not_owner_names_the_owner() {
        let owner = NodeId::from_bytes([7; 32]);
        let problem = problem(&ApplicationError::NotOwner { owner });

        assert_eq!(problem.status, 409);
        assert_eq!(problem.owner, Some(owner.to_string()));
    }

    #[test]
    fn server_failures_do_not_leak_the_cause() {
        let cause = std::io::Error::other("senha do banco: segredo");
        let problem = problem(&ApplicationError::Infrastructure(Box::new(cause)));

        assert_eq!(problem.status, 500);
        assert_eq!(problem.detail, None);
    }
}
