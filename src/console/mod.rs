mod billing_expire;
mod inspire;

use laravel::schedule::{self, Schedule};

use crate::jobs::ExpireOverdue;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.job(ExpireOverdue).daily_at("02:00");
}
