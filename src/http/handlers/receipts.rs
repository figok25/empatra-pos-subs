//! The receipt of a sale, for the cashier panel (blueprint 4.3 D, D94 and D101). It is a page made to be printed from
//! the browser. A cashier may open the receipts of their own sales only; an admin, any receipt of the tenant.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::models::{AreaPolicy, Member, Outlet, Role, Sale, SaleItem, SalePayment, User, within_tenant};

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::cashier_panel, ()).await?;

    let (tenant, _) = tenant_context().await?;

    let (sale, items, payment, outlet, member) = within_tenant(async || {
        let sale = Sale::find(id).await?.or_abort(404)?;
        // Only the admin, or the cashier who made the sale, may open its receipt.
        (user.role == Role::TenantAdmin || sale.created_by_id == Some(user.id))
            .then_some(())
            .or_abort(403)?;
        let items = SaleItem::query()
            .filter(SaleItem::sale_id.eq(sale.id))
            .order_by(SaleItem::id.asc())
            .get()
            .await?;
        let payment = SalePayment::query()
            .filter(SalePayment::sale_id.eq(sale.id))
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("a sale has no payment"))?;
        let outlet = Outlet::find(sale.outlet_id).await?;
        let member = match sale.member_id {
            Some(member_id) => Member::find(member_id).await?,
            None => None,
        };

        Ok((sale, items, payment, outlet, member))
    })
    .await?;
    let cashier = match sale.created_by_id {
        Some(id) => User::find(id).await?.map(|person| person.name),
        None => None,
    };

    Ok(inertia::render(
        "cashier/Receipt",
        props! {
            "tenant" => &tenant.name,
            "outlet" => outlet.map(|outlet| json!({
                "name": outlet.name,
                "address": outlet.address,
                "phone": outlet.phone,
                "receipt_footer": outlet.receipt_footer,
            })),
            "sale" => json!({
                "number": &sale.number,
                "status": &sale.status,
                "total": sale.total.to_string(),
                "created_at": &sale.created_at,
            }),
            "items" => items
                .iter()
                .map(|item| json!({
                    "name": &item.name,
                    "unit": &item.unit,
                    "quantity": item.quantity.to_string(),
                    "unit_price": item.unit_price.to_string(),
                    "line_total": item.line_total.to_string(),
                }))
                .collect::<Vec<_>>(),
            "payment" => json!({
                "method": &payment.payment_method,
                "amount": payment.amount.to_string(),
                "tendered": payment.tendered.as_ref().map(|amount| amount.to_string()),
                "change": payment.change_given.as_ref().map(|amount| amount.to_string()),
            }),
            "cashier" => cashier,
            "member" => member.map(|member| member.name),
        },
    ))
}
