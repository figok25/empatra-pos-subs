//! Expenses for the tenant's admin: a list, a form, and the saved document. A tenant table, so a route parameter is
//! a plain id looked up inside `within_tenant`. An expense is final: there is no edit and no delete here (a mistake
//! is put right by voiding it, patch 4.7).

use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions::{self, ExpenseInput};
use crate::models::{AreaPolicy, Expense, ExpenseCategory, Outlet, User, within_tenant};

const PER_PAGE: u64 = 25;

#[laravel::input]
pub struct SaveExpense {
    #[validate(min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "outlet")]
    outlet_id: Option<u64>,
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "kategori")]
    category_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "keterangan")]
    description: String,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 2).message(":Attribute maksimal 2 angka di belakang koma."), min_value(0.01).message(":Attribute harus lebih dari nol."), max_value(999999999999).message(":Attribute terlalu besar."), invalid = ":Attribute tidak valid.", label = "jumlah")]
    amount: Decimal,
    #[validate(required.message(":Attribute wajib diisi."), invalid = "Format :attribute tidak valid.", label = "tanggal")]
    spent_on: Date,
    #[validate(required.message(":Attribute wajib diisi."), one_of("cash", "transfer", "qris", "other").message(":Attribute tidak valid."), label = "cara bayar")]
    payment_method: String,
}

impl ValidatesRequest for SaveExpense {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    let (expenses, categories, outlets) = within_tenant(async || {
        let expenses = Expense::query()
            .order_by(Expense::spent_on.desc())
            .order_by(Expense::id.desc())
            .paginate(PER_PAGE)
            .await?;
        let categories = ExpenseCategory::query().get().await?;
        let outlets = Outlet::query().get().await?;

        Ok((expenses, categories, outlets))
    })
    .await?;

    Ok(inertia::render(
        "admin/expenses/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "expenses" => expenses,
            "categories" => names(categories.iter().map(|category| (category.id, category.name.as_str()))),
            "outlets" => names(outlets.iter().map(|outlet| (outlet.id, outlet.name.as_str()))),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    let (categories, outlets) = within_tenant(async || {
        let categories = ExpenseCategory::query()
            .filter(ExpenseCategory::is_active.eq(true))
            .order_by(ExpenseCategory::name.asc())
            .get()
            .await?;
        let outlets = Outlet::query()
            .filter(Outlet::is_active.eq(true))
            .order_by(Outlet::name.asc())
            .get()
            .await?;

        Ok((categories, outlets))
    })
    .await?;

    Ok(inertia::render(
        "admin/expenses/Create",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "categories" => categories.iter().map(|category| json!({ "id": category.id, "name": &category.name })).collect::<Vec<_>>(),
            "outlets" => outlets.iter().map(|outlet| json!({ "id": outlet.id, "name": &outlet.name })).collect::<Vec<_>>(),
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SaveExpense>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let expense = actions::create_expense(
        &user,
        ExpenseInput {
            outlet_id: form.outlet_id,
            category_id: form.category_id,
            description: form.description,
            amount: form.amount,
            spent_on: form.spent_on,
            payment_method: form.payment_method,
        },
    )
    .await?;

    Ok(Redirect::to(format!("/admin/expenses/{}", expense.id))
        .with("status", format!("Pengeluaran {} tersimpan.", expense.number)))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    let (expense, category, outlet) = within_tenant(async || {
        let expense = Expense::find(id).await?.or_abort(404)?;
        let category = ExpenseCategory::find(expense.category_id).await?;
        let outlet = match expense.outlet_id {
            Some(outlet_id) => Outlet::find(outlet_id).await?,
            None => None,
        };

        Ok((expense, category, outlet))
    })
    .await?;

    let creator = match expense.created_by_id {
        Some(id) => User::find(id).await?.map(|creator| creator.name),
        None => None,
    };

    Ok(inertia::render(
        "admin/expenses/Show",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "expense" => &expense,
            "category" => category.map(|category| category.name),
            "outlet" => outlet.map(|outlet| outlet.name),
            "creator" => creator,
        },
    ))
}

/// `id => name`, for the list to show names beside the ids of a page of expenses.
fn names<'a>(pairs: impl Iterator<Item = (u64, &'a str)>) -> HashMap<u64, String> {
    pairs.map(|(id, name)| (id, name.to_string())).collect()
}
