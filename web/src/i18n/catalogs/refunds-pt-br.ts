import type { Translation } from "../message.ts";
import type { refundsEn } from "./refunds-en.ts";

const refundsPtBr: Translation<typeof refundsEn> = {
  "refunds.action": "Estornar",
  "refunds.new_title": "Estornar compra",
  "refunds.amend_title": "Alterar estorno",
  "refunds.void_title": "Anular estorno",
  "refunds.summary": "{name} · {amount} em {date}",
  "refunds.summary_installments": "{name} · {amount} em {count} parcelas, em {date}",
  "refunds.left": "Ainda dá para estornar até {amount}.",
  "refunds.rule": "Como ficam as parcelas",
  "refunds.card_rule": "Estornos em parcelas",
  "refunds.rule_credit": "Um crédito só",
  "refunds.rule_credit_note":
    "As parcelas continuam sendo cobradas; o valor todo volta como um crédito.",
  "refunds.rule_cancel_last": "Cancelar as últimas parcelas",
  "refunds.rule_cancel_last_note": "As últimas parcelas a cobrar diminuem ou saem primeiro.",
  "refunds.rule_cancel_next": "Cancelar as próximas parcelas",
  "refunds.rule_cancel_next_note": "As próximas parcelas diminuem ou saem primeiro.",
  "refunds.rule_spread": "Reduzir todas as parcelas",
  "refunds.rule_spread_note": "O mesmo valor sai de cada parcela a cobrar.",
  "refunds.closed_note": "O que já está em fatura fechada volta como crédito.",
  "refunds.saving": "Estornando…",
  "refunds.load_failed": "Não foi possível carregar a compra.",
  "refunds.save_failed": "Não foi possível salvar. Tente de novo.",
  "refunds.changed": "Este estorno mudou em outro lugar. Confira e tente de novo.",
  "refunds.void_body":
    "Anular este estorno de {amount}? A fatura volta a cobrar o valor e o limite volta a ser usado. Não dá para desfazer.",
  "refunds.recorded_toast": "Estorno registrado",
  "refunds.amended_saved": "Estorno salvo",
  "refunds.voided_toast": "Estorno anulado",
  "refunds.amount": "{amount} estornado",
  "refunds.holds":
    "{amount} estornado. Anule o estorno para trocar o cartão ou anular esta compra.",
  "statement.refunds": "Estornos",
  "statement.refund_name": "estorno de {name}",
  "statement.off_this": "{amount} a menos nesta fatura",
  "statement.refund_closed": "Fatura fechada: não pode mudar",
  "statement.credit_carried": "Crédito de {month}",
  "statement.credit_carried_note": "De uma fatura anterior",
  "statement.credit_total": "Crédito nesta fatura",
  "statement.credit_note": "Nada a pagar. Sai da próxima fatura.",
};

export { refundsPtBr };
