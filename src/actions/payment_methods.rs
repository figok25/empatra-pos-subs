/// How money was paid, for expenses and, later, purchases and sales. Stored as text; the database accepts only
/// these four. Recording a method does not mean the application moves money.
pub const PAYMENT_METHODS: [&str; 4] = ["cash", "transfer", "qris", "other"];
