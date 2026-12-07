fn f(order: Order) -> Invoice {
    let total = order.line_total + order.sales_tax;
    #[allow(clippy::cast_precision_loss, reason = "a cast loses precision here")]
    let invoice = order.invoice_total(total);
    order.line_total = invoice;
    invoice
}
