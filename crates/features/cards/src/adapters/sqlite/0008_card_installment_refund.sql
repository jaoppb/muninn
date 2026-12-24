-- What a refund does to the installments of a purchase on the card, unless the refund says.
ALTER TABLE cards_credit_cards ADD COLUMN installment_refund TEXT NOT NULL DEFAULT 'credit';
