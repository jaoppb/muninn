# Glossary

The words below are Muninn's domain language. Code, documentation, the API and both translations use them with exactly this meaning.

## Domain terms

| Term (code and English) | Brazilian Portuguese | Meaning |
|-------------------------|----------------------|---------|
| Bank account | Conta bancária | An account the person holds at a bank or wallet, with one currency |
| Bank | Banco | A bank or company a bank account or credit card belongs to, with a name and an optional icon. Muninn makes the known ones for each person, who can add their own |
| Card product | Produto de cartão | A named card a known bank issues, such as Nubank Ultravioleta |
| Credit card | Cartão de crédito | A card with a limit, a closing day and a due day |
| Statement | Fatura | The purchases of one card between two closing days, paid at once. It is called by the month of its normal due day, by the days the card had when it was made |
| Expense | Despesa | Money leaving a bank account or charged on a credit card |
| Income | Receita | Money entering a bank account |
| Entry | Lançamento | An expense or an income |
| Place | Local | Where an expense was made |
| Source | Fonte | Who paid an income |
| Payroll | Folha de pagamento | An income an employer pays through its payroll, as a salary. A payment method of incomes only |
| Tag | Etiqueta | A free label on an entry |
| Transfer | Transferência | Money moved between two accounts of the same person |
| Early payment | Antecipação | A payment of the open statement, dated before its closing date. It lowers what is due and frees the limit, and is not an expense |
| Refund | Estorno | Money returned on a purchase of a credit card, wholly or in part: a dated credit on a statement, not an income. In Portuguese **estorno** only ever means this; voiding is **anular** |
| Installment | Parcela | One part of an expense split over consecutive statements |
| Recurrence | Recorrência | A rule that produces an expected entry every N weeks or every N months |
| Occurrence | Ocorrência | One expected entry of a recurrence, pending until confirmed. It is identified by its recurrence and its period |
| Period | Período | The month or ISO week an occurrence belongs to |
| Overdue | Atrasada | A pending occurrence whose date is before the person's today |
| Adjustment | Ajuste | The value and date a person gives one pending occurrence in place of the scheduled ones |
| Skip | Pular | To settle an occurrence without an entry |
| Projection | Projeção | The expected income, expenses and balances of future months |
| Shared account | Conta compartilhada | An account several people record on |
| Time zone | Fuso horário | The IANA zone a person's days are counted in: their own choice, or the server's default |
| Today | Hoje | The latest day a person has reached under any zone that has applied to them. It never goes back |

## The two readings of a month

| Reading (code and English) | Brazilian Portuguese | Meaning |
|----------------------------|----------------------|---------|
| Spent | Gasto | Every expense by the day it was made, on a bank account or a credit card, less its refunds, which count in the month of the purchase, plus the interest charged on a carried statement amount, on the day of the partial payment |
| Left the accounts | Saiu das contas | The expenses paid from a bank account by their date and the statement payments by the payment date. A card purchase leaves the accounts only when its statement is paid. Transfers are in neither reading |

Carried interest counts in the interest tag, which Muninn makes for each person as `Juros` or `Interest`. In "left the accounts" by tag, a statement payment is divided over the tags of what its statement holds; a carried line is traced back to the purchases it came from, and its interest to the interest tag.

"Projection" is always the product term above. The event-sourcing tables derived from events are called **read models**, never projections.

## Terms that are never translated

These are Brazilian financial instruments or documents. They keep this exact spelling in every language, in the interface, the API and the code.

| Term | What it is |
|------|------------|
| boleto | A payment slip with a barcode and a due date |
| Pix | The instant payment system of the Central Bank of Brazil |
| TED | A same-day bank transfer |
| CPF | The individual taxpayer number |
| CNPJ | The company taxpayer number |

Adding a term to this list is a change to this file in the pull request that introduces it. The web app's translation check (see `docs/architecture.md`, Localization) fails when a listed term is missing from a message that carries it in the other language.
