use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    activity, areas, auth, billing, cashier_activation, cashier_lookup, cashier_passwords, cashiers, categories,
    category_activation, dashboard, expense_categories, expense_category_activation, expenses, invoice_requests,
    invoices, member_activation, members, outlet_activation, outlets, payments, plans, platform_settings,
    product_activation, products, purchase_payments, purchases, receipts, sales, stock_adjustments, stocks,
    supplier_activation, suppliers, tenant_contacts, tenants, trial_extensions, trials, unit_activation, units,
    warehouse_activation, warehouses,
};
use crate::http::middleware::{Feature, Needs, check_subscription, require_feature, resolve_tenant};

pub fn routes(route: &mut Router) {
    route.get("/", dashboard::root);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.get("/platform", areas::platform);
        route.get("/platform/tenants/create", tenants::create);
        route.post("/platform/tenants", tenants::store);
        route.get("/platform/tenants/{tenant}", tenants::show);
        route.post("/platform/tenants/{tenant}/suspend", tenants::suspend);
        route.post("/platform/tenants/{tenant}/reactivate", tenants::reactivate);
        route.put("/platform/tenants/{tenant}/contact", tenant_contacts::update);
        route.post("/platform/tenants/{tenant}/trial", trials::store);
        route.delete("/platform/tenants/{tenant}/trial", trials::destroy);
        route.post("/platform/tenants/{tenant}/trial/extension", trial_extensions::store);
        route.get("/platform/activity", activity::index);
        route.get("/platform/plans", plans::index);
        route.get("/platform/plans/create", plans::create);
        route.post("/platform/plans", plans::store);
        route.get("/platform/plans/{plan}/edit", plans::edit);
        route.put("/platform/plans/{plan}", plans::update);
        route.get("/platform/settings", platform_settings::edit);
        route.put("/platform/settings", platform_settings::update);
        route.get("/platform/invoices", invoices::index);
        route.get("/platform/invoices/create", invoices::create);
        route.post("/platform/invoices", invoices::store);
        route.post("/platform/invoices/{invoice}/void", invoices::void);
        route.get("/platform/payments", payments::index);
        route.get("/platform/payments/{platform_payment}", payments::show);
        route.get("/platform/payments/{platform_payment}/proof", payments::proof);
        route.post("/platform/payments/{platform_payment}/approve", payments::approve);
        route.post("/platform/payments/{platform_payment}/reject", payments::reject);
        route.post("/logout", auth::logout);

        route.middleware(resolve_tenant).group(|route| {
            route.middleware(check_subscription(Needs::Billing)).group(|route| {
                route.get("/admin", areas::admin);
                route.get("/admin/billing", billing::index);
                route.get("/admin/billing/invoices/create", invoice_requests::create);
                route.post("/admin/billing/invoices", invoice_requests::store);
                route.get("/admin/billing/{invoice}", billing::show);
                route.delete("/admin/billing/{invoice}", invoice_requests::destroy);
                route.post("/admin/billing/{invoice}/payments", billing::store);
                route.get("/admin/billing/payments/{payment}/proof", billing::proof);
            });

            route.middleware(check_subscription(Needs::Operations)).group(|route| {
                route.get("/kasir", areas::cashier);
                route.get("/kasir/products", cashier_lookup::products);
                route.get("/kasir/members", cashier_lookup::members);
                route.post("/kasir/sales", sales::store);
                route.get("/kasir/sales/{sale}/receipt", receipts::show);
                route.get("/admin/outlets", outlets::index);
                route.get("/admin/outlets/create", outlets::create);
                route.post("/admin/outlets", outlets::store);
                route.get("/admin/outlets/{outlet}/edit", outlets::edit);
                route.put("/admin/outlets/{outlet}", outlets::update);
                route.post("/admin/outlets/{outlet}/activation", outlet_activation::store);
                route.delete("/admin/outlets/{outlet}/activation", outlet_activation::destroy);
                route.get("/admin/cashiers", cashiers::index);
                route.get("/admin/cashiers/create", cashiers::create);
                route.post("/admin/cashiers", cashiers::store);
                route.get("/admin/cashiers/{cashier}/edit", cashiers::edit);
                route.put("/admin/cashiers/{cashier}", cashiers::update);
                route.get("/admin/cashiers/{cashier}/password", cashier_passwords::edit);
                route.put("/admin/cashiers/{cashier}/password", cashier_passwords::update);
                route.post("/admin/cashiers/{cashier}/activation", cashier_activation::store);
                route.delete("/admin/cashiers/{cashier}/activation", cashier_activation::destroy);
                route.get("/admin/categories", categories::index);
                route.get("/admin/categories/create", categories::create);
                route.post("/admin/categories", categories::store);
                route.get("/admin/categories/{category}/edit", categories::edit);
                route.put("/admin/categories/{category}", categories::update);
                route.post("/admin/categories/{category}/activation", category_activation::store);
                route.delete("/admin/categories/{category}/activation", category_activation::destroy);
                route.get("/admin/products", products::index);
                route.get("/admin/products/create", products::create);
                route.post("/admin/products", products::store);
                route.get("/admin/products/{product}/edit", products::edit);
                route.put("/admin/products/{product}", products::update);
                route.post("/admin/products/{product}/activation", product_activation::store);
                route.delete("/admin/products/{product}/activation", product_activation::destroy);
                route.get("/admin/suppliers", suppliers::index);
                route.get("/admin/suppliers/create", suppliers::create);
                route.post("/admin/suppliers", suppliers::store);
                route.get("/admin/suppliers/{supplier}/edit", suppliers::edit);
                route.put("/admin/suppliers/{supplier}", suppliers::update);
                route.post("/admin/suppliers/{supplier}/activation", supplier_activation::store);
                route.delete("/admin/suppliers/{supplier}/activation", supplier_activation::destroy);
                route.middleware(require_feature(Feature::Members)).group(|route| {
                    route.get("/admin/members", members::index);
                    route.get("/admin/members/create", members::create);
                    route.post("/admin/members", members::store);
                    route.get("/admin/members/{member}/edit", members::edit);
                    route.put("/admin/members/{member}", members::update);
                    route.post("/admin/members/{member}/activation", member_activation::store);
                    route.delete("/admin/members/{member}/activation", member_activation::destroy);
                });
                route.get("/admin/purchases", purchases::index);
                route.get("/admin/purchases/create", purchases::create);
                route.post("/admin/purchases", purchases::store);
                route.get("/admin/purchases/{purchase}", purchases::show);
                route.get("/admin/purchases/{purchase}/edit", purchases::edit);
                route.put("/admin/purchases/{purchase}", purchases::update);
                route.delete("/admin/purchases/{purchase}", purchases::destroy);
                route.post("/admin/purchases/{purchase}/receive", purchases::receive);
                route.post("/admin/purchases/{purchase}/payments", purchase_payments::store);
                route.post(
                    "/admin/purchases/{purchase}/payments/{payment}/cancel",
                    purchase_payments::cancel,
                );
                route.get("/admin/expense-categories", expense_categories::index);
                route.get("/admin/expense-categories/create", expense_categories::create);
                route.post("/admin/expense-categories", expense_categories::store);
                route.get(
                    "/admin/expense-categories/{expense_category}/edit",
                    expense_categories::edit,
                );
                route.put(
                    "/admin/expense-categories/{expense_category}",
                    expense_categories::update,
                );
                route.post(
                    "/admin/expense-categories/{expense_category}/activation",
                    expense_category_activation::store,
                );
                route.delete(
                    "/admin/expense-categories/{expense_category}/activation",
                    expense_category_activation::destroy,
                );
                route.get("/admin/expenses", expenses::index);
                route.get("/admin/expenses/create", expenses::create);
                route.post("/admin/expenses", expenses::store);
                route.get("/admin/expenses/{expense}", expenses::show);
                route.get("/admin/stocks", stocks::index);
                route.get("/admin/stock-adjustments", stock_adjustments::index);
                route.get("/admin/stock-adjustments/create", stock_adjustments::create);
                route.post("/admin/stock-adjustments", stock_adjustments::store);
                route.get("/admin/stock-adjustments/{adjustment}", stock_adjustments::show);
                route.get("/admin/units", units::index);
                route.get("/admin/units/create", units::create);
                route.post("/admin/units", units::store);
                route.get("/admin/units/{unit}/edit", units::edit);
                route.put("/admin/units/{unit}", units::update);
                route.post("/admin/units/{unit}/activation", unit_activation::store);
                route.delete("/admin/units/{unit}/activation", unit_activation::destroy);
                route.get("/admin/warehouses", warehouses::index);
                route.get("/admin/warehouses/create", warehouses::create);
                route.post("/admin/warehouses", warehouses::store);
                route.get("/admin/warehouses/{warehouse}/edit", warehouses::edit);
                route.put("/admin/warehouses/{warehouse}", warehouses::update);
                route.post("/admin/warehouses/{warehouse}/activation", warehouse_activation::store);
                route.delete(
                    "/admin/warehouses/{warehouse}/activation",
                    warehouse_activation::destroy,
                );
            });
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
