# Glossary

The words below are Muninn's domain language. Code, documentation, the API and both translations use them with exactly this meaning.

## Domain terms

| Term (code and English) | Brazilian Portuguese | Meaning |
|-------------------------|----------------------|---------|
| Bank account | Conta bancária | An account the person holds at a bank or wallet, with one currency |
| Bank | Banco | A bank or company a bank account or credit card belongs to, with a name and an optional icon. Muninn makes the known ones for each person, who can add their own |
| Card product | Produto de cartão | A named card a known bank issues, such as Nubank Ultravioleta |
| Credit card | Cartão de crédito | A card with a limit, a closing day and a due day |
| Statement | Fatura | The purchases of one card between two closing days, paid at once |
| Expense | Despesa | Money leaving a bank account or charged on a credit card |
| Income | Receita | Money entering a bank account |
| Entry | Lançamento | An expense or an income |
| Place | Local | Where an expense was made |
| Source | Fonte | Who paid an income |
| Tag | Etiqueta | A free label on an entry |
| Transfer | Transferência | Money moved between two accounts of the same person |
| Installment | Parcela | One part of an expense split over consecutive statements |
| Recurrence | Recorrência | A rule that produces an expected entry every week or month |
| Occurrence | Ocorrência | One expected entry of a recurrence, pending until confirmed |
| Projection | Projeção | The expected income, expenses and balances of future months |
| Shared account | Conta compartilhada | An account several people record on |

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
