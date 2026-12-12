mod billing_expire;
mod inspire;

use laravel::schedule::{self, Schedule};

use crate::jobs::ExpireOverdue;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    // The scheduler works in UTC, so 19:00 UTC is 02:00 in Jakarta (UTC+7, no daylight saving).
    schedule.job(ExpireOverdue).daily_at("19:00");
}
