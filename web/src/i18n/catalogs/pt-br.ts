import type { Translation } from "../message.ts";
import type { en } from "./en.ts";

const ptBr = {
  "error.unknown": "Algo deu errado.",
  "error.not_found": "Não foi possível encontrar isto.",
  "error.method_not_allowed": "Esta ação não está disponível.",
  "error.internal_error": "O servidor falhou. Tente novamente mais tarde.",
  "error.unavailable": "O servidor está ocupado. Tente novamente em instantes.",
  "error.invalid_request": "Não foi possível ler a solicitação.",
  "error.invalid_credentials": "E-mail ou senha incorretos.",
  "error.unauthenticated": "Entre para continuar.",
  "error.registration_closed": "O cadastro está fechado.",
  "error.invalid_setup_token": "O token de configuração está incorreto.",
  "error.email_taken": "Este e-mail já está cadastrado.",
  "error.already_exists": "Isto já existe.",
  "error.invalid_email": "Informe um endereço de e-mail válido.",
  "error.password_too_short": "Use pelo menos 12 caracteres.",
  "error.password_too_long": "Use no máximo 128 caracteres.",
  "error.password_is_email": "A senha não pode ser o seu e-mail.",
} as const satisfies Translation<typeof en>;

export { ptBr };
