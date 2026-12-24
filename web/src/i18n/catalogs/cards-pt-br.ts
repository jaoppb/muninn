import type { Translation } from "../message.ts";
import type { cardsEn } from "./cards-en.ts";

const cardsPtBr: Translation<typeof cardsEn> = {
  "nav.cards": "Cartões",
  "cards.add": "Adicionar cartão",
  "cards.adding": "Adicionando…",
  "cards.new_title": "Novo cartão",
  "cards.edit": "Editar",
  "cards.edit_title": "Editar cartão",
  "cards.archive": "Arquivar",
  "cards.archive_title": "Arquivar cartão",
  "cards.archiving": "Arquivando…",
  "cards.archive_body":
    "Arquivar {name}? As faturas e o histórico são mantidos e ele não aceita novas compras. Esta ação não pode ser desfeita.",
  "cards.name": "Nome do cartão",
  "cards.name_placeholder": "ex.: Nubank da Ana",
  "cards.limit": "Limite",
  "cards.closing_day": "Dia do fechamento",
  "cards.due_day": "Dia do vencimento",
  "cards.days_note": "Os novos dias valem só para as faturas ainda abertas.",
  "cards.last_four": "4 dígitos finais (opcional)",
  "cards.privacy": "Nunca pedimos o número completo nem o código de segurança.",
  "cards.which": "Qual cartão?",
  "cards.other": "Outro cartão",
  "cards.closes": "Fecha",
  "cards.due": "Vence",
  "cards.day": "Dia {day}",
  "cards.list": "Seus cartões",
  "cards.preview": "Prévia de {name}",
  "cards.archived_heading": "Arquivados",
  "cards.archived_on": "Arquivado em {date}",
  "cards.empty_title": "Nenhum cartão ainda",
  "cards.empty_body":
    "Adicione um cartão para acompanhar a fatura, o limite e o que é cobrado nele.",
  "cards.error_title": "Não foi possível carregar seus cartões",
  "cards.added_toast": "Cartão adicionado",
  "cards.edited_saved": "Cartão salvo",
  "cards.archived_toast": "Cartão arquivado",
  "cards.changed_elsewhere": "Este cartão mudou em outro lugar. Confira e tente de novo.",
};

export { cardsPtBr };
