//! Email notifications sent to an event's creator when people respond.
//!
//! The frontend saves availability on every click/drag, so changes are
//! debounced per event: an email is only sent once no one has changed their
//! availability for `NOTIFICATION_DELAY_SECONDS`, and it includes everyone who
//! changed something in that window plus the current answers of all people.
//! Pending notifications live in memory, so they're lost if the API restarts
//! during the delay.

use std::{
    collections::{BTreeMap, HashMap},
    env,
    sync::Arc,
    time::Duration,
};

use chrono::{
    Datelike, Duration as ChronoDuration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc,
};
use chrono_tz::Tz;
use common::{Adaptor, Event, Person};
use serde_json::json;
use tokio::sync::Mutex;

use crate::ApiState;

const MAILJET_SEND_URL: &str = "https://api.mailjet.com/v3.1/send";
const DEFAULT_DELAY_SECONDS: u64 = 120;
const SLOT_MINUTES: i64 = 15;
/// Limit on how many "best time" ranges are listed in an email
const MAX_BEST_RANGES: usize = 10;

pub struct Notifier {
    mailer: Option<Mailer>,
    delay: Duration,
    frontend_url: String,
    /// Event ID -> changes waiting to be sent
    pending: std::sync::Mutex<HashMap<String, Pending>>,
}

#[derive(Default)]
struct Pending {
    generation: u64,
    names: Vec<String>,
}

struct Mailer {
    client: reqwest::Client,
    api_key: String,
    secret_key: String,
    sender_email: String,
    sender_name: String,
    /// Overridable with MAILJET_API_URL, e.g. to test against a local mock
    send_url: String,
}

impl Notifier {
    pub fn from_env() -> Self {
        // Empty values count as unset (e.g. blank entries in a compose .env file)
        let var = |name: &str| env::var(name).ok().filter(|v| !v.trim().is_empty());
        let mailer = match (
            var("MAILJET_API_KEY"),
            var("MAILJET_SECRET_KEY"),
            var("MAILJET_SENDER_EMAIL"),
        ) {
            (Some(api_key), Some(secret_key), Some(sender_email)) => {
                println!("📧 Email notifications enabled (Mailjet)");
                Some(Mailer {
                    client: reqwest::Client::builder()
                        .timeout(Duration::from_secs(15))
                        .build()
                        .expect("Failed to build HTTP client"),
                    api_key,
                    secret_key,
                    sender_email,
                    sender_name: var("MAILJET_SENDER_NAME").unwrap_or_else(|| "Creneau".to_owned()),
                    send_url: var("MAILJET_API_URL").unwrap_or_else(|| MAILJET_SEND_URL.to_owned()),
                })
            }
            _ => {
                println!("📭 Email notifications disabled (set MAILJET_API_KEY, MAILJET_SECRET_KEY and MAILJET_SENDER_EMAIL to enable)");
                None
            }
        };

        let delay = env::var("NOTIFICATION_DELAY_SECONDS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(DEFAULT_DELAY_SECONDS);

        let frontend_url = var("FRONTEND_URL")
            .unwrap_or_else(|| "http://localhost:1234".to_owned())
            .trim_end_matches('/')
            .to_owned();

        Self {
            mailer,
            delay: Duration::from_secs(delay),
            frontend_url,
            pending: Default::default(),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.mailer.is_some()
    }

    /// Record that a person changed their availability, returning the
    /// generation the caller should check after the delay
    fn record_change(&self, event_id: &str, person_name: &str) -> u64 {
        let mut pending = self.pending.lock().unwrap();
        let entry = pending.entry(event_id.to_owned()).or_default();
        entry.generation += 1;
        if !entry
            .names
            .iter()
            .any(|n| n.to_lowercase() == person_name.to_lowercase())
        {
            entry.names.push(person_name.to_owned());
        }
        entry.generation
    }

    /// If no change happened since `generation`, take the pending names
    fn take_if_current(&self, event_id: &str, generation: u64) -> Option<Vec<String>> {
        let mut pending = self.pending.lock().unwrap();
        match pending.get(event_id) {
            Some(p) if p.generation == generation => pending.remove(event_id).map(|p| p.names),
            _ => None,
        }
    }
}

/// Queue a notification for `event` because `person_name` changed their
/// availability. Does nothing if the event has no notification email or
/// emails aren't configured.
pub fn schedule<A: Adaptor + 'static>(
    state: Arc<Mutex<ApiState<A>>>,
    notifier: Arc<Notifier>,
    event: Event,
    person_name: String,
) {
    let Some(to) = event.notification_email.clone() else {
        return;
    };
    if !notifier.is_enabled() {
        return;
    }

    let generation = notifier.record_change(&event.id, &person_name);

    tokio::spawn(async move {
        tokio::time::sleep(notifier.delay).await;

        // Someone changed something since, a later task will send the email
        let Some(names) = notifier.take_if_current(&event.id, generation) else {
            return;
        };

        let people = {
            let state = state.lock().await;
            state
                .adaptor
                .get_people(event.id.clone())
                .await
                .map_err(|e| e.to_string())
        };
        let people = match people {
            Ok(Some(people)) => people,
            Ok(None) => return, // Event was deleted
            Err(e) => {
                tracing::error!(error = %e, event_id = %event.id, "Failed to load people for notification");
                return;
            }
        };

        let url = format!("{}/{}", notifier.frontend_url, event.id);
        let email = render_email(&event, &names, &people, &url, Utc::now().date_naive());

        if let Some(mailer) = &notifier.mailer {
            match mailer.send(&to, &email).await {
                Ok(()) => tracing::info!(event_id = %event.id, "Sent notification email"),
                Err(e) => {
                    tracing::error!(error = %e, event_id = %event.id, "Failed to send notification email")
                }
            }
        }
    });
}

impl Mailer {
    async fn send(&self, to: &str, email: &Email) -> Result<(), String> {
        let res = self
            .client
            .post(&self.send_url)
            .basic_auth(&self.api_key, Some(&self.secret_key))
            .json(&json!({
                "Messages": [{
                    "From": { "Email": self.sender_email, "Name": self.sender_name },
                    "To": [{ "Email": to }],
                    "Subject": email.subject,
                    "TextPart": email.text,
                    "HTMLPart": email.html,
                }]
            }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if res.status().is_success() {
            Ok(())
        } else {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            Err(format!("Mailjet returned {}: {}", status, body))
        }
    }
}

// Rendering

#[derive(Debug)]
struct Email {
    subject: String,
    text: String,
    html: String,
}

/// A 15 minute slot, converted to the event's timezone
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Slot {
    /// Orders slots chronologically, or by weekday for weekday events
    sort_key: (i64, NaiveTime),
    local: NaiveDateTime,
}

struct Range {
    group: String,
    start: NaiveDateTime,
    end: NaiveDateTime,
}

/// Language of the notification email, chosen from the site language the
/// event was created in
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Fr,
}

impl Lang {
    pub fn from_code(code: Option<&str>) -> Self {
        match code {
            Some(c) if c.to_lowercase().starts_with("fr") => Lang::Fr,
            _ => Lang::En,
        }
    }

    /// Separator between a label and its value (French puts a space before colons)
    fn colon(self) -> &'static str {
        match self {
            Lang::En => ": ",
            Lang::Fr => " : ",
        }
    }

    /// "Alice updated their availability", without the event name
    fn updated(self, names: &[String]) -> String {
        let joined = self.join_names(names);
        match (self, names.len() == 1) {
            (Lang::En, true) => format!("{} updated their availability", joined),
            (Lang::En, false) => format!("{} updated availability", joined),
            (Lang::Fr, true) => format!("{} a mis à jour ses disponibilités", joined),
            (Lang::Fr, false) => format!("{} ont mis à jour leurs disponibilités", joined),
        }
    }

    fn subject(self, names: &[String], event_name: &str) -> String {
        match self {
            Lang::En => format!("{} for {}", self.updated(names), event_name),
            Lang::Fr => format!("{} pour {}", self.updated(names), event_name),
        }
    }

    fn join_names(self, names: &[String]) -> String {
        let (and, someone, others) = match self {
            Lang::En => ("and", "Someone", "others"),
            Lang::Fr => ("et", "Quelqu'un", "autres"),
        };
        match names {
            [] => someone.to_owned(),
            [a] => a.clone(),
            [a, b] => format!("{} {} {}", a, and, b),
            [a, b, c] => format!("{}, {} {} {}", a, b, and, c),
            [a, b, rest @ ..] => format!("{}, {} {} {} {}", a, b, and, rest.len(), others),
        }
    }

    fn responded(self, total: usize) -> String {
        match (self, total == 1) {
            (Lang::En, true) => format!("{} person has responded so far", total),
            (Lang::En, false) => format!("{} people have responded so far", total),
            (Lang::Fr, true) => format!("{} personne a répondu jusqu'à présent", total),
            (Lang::Fr, false) => format!("{} personnes ont répondu jusqu'à présent", total),
        }
    }

    fn timezone(self) -> &'static str {
        match self {
            Lang::En => "Timezone",
            Lang::Fr => "Fuseau horaire",
        }
    }

    fn times_are_in(self, tz: &str) -> String {
        match self {
            Lang::En => format!("Times are in {}.", tz),
            Lang::Fr => format!("Les horaires sont indiqués dans le fuseau {}.", tz),
        }
    }

    fn best_summary(self, max: usize, total: usize) -> String {
        match (self, max == total) {
            (Lang::En, true) => format!("Everyone ({}) is available", total),
            (Lang::En, false) => format!("{} of {} people available", max, total),
            (Lang::Fr, true) => format!("Tout le monde ({}) est disponible", total),
            (Lang::Fr, false) if max == 1 => format!("1 personne disponible sur {}", total),
            (Lang::Fr, false) => format!("{} personnes disponibles sur {}", max, total),
        }
    }

    fn best_times(self) -> &'static str {
        match self {
            Lang::En => "Best times",
            Lang::Fr => "Meilleurs créneaux",
        }
    }

    fn current_answers(self) -> &'static str {
        match self {
            Lang::En => "Current answers",
            Lang::Fr => "Réponses actuelles",
        }
    }

    fn and_more(self, n: usize) -> String {
        match self {
            Lang::En => format!("and {} more", n),
            Lang::Fr => format!("et {} autres", n),
        }
    }

    fn see_full(self) -> &'static str {
        match self {
            Lang::En => "See the full availability",
            Lang::Fr => "Voir toutes les disponibilités",
        }
    }

    fn view_event(self) -> &'static str {
        match self {
            Lang::En => "View the event",
            Lang::Fr => "Voir l'événement",
        }
    }

    fn footer(self) -> &'static str {
        match self {
            Lang::En => "You're receiving this because this address was entered when the event was created.",
            Lang::Fr => "Vous recevez cet e-mail car cette adresse a été indiquée lors de la création de l'événement.",
        }
    }

    /// Day label, e.g. "Monday 14 July 2025" / "lundi 14 juillet 2025", or
    /// only the weekday for weekday events
    fn format_day(self, local: NaiveDateTime, is_weekdays: bool) -> String {
        match self {
            Lang::En if is_weekdays => local.format("%A").to_string(),
            Lang::En => local.format("%A %-d %B %Y").to_string(),
            Lang::Fr => {
                const WEEKDAYS: [&str; 7] = [
                    "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
                ];
                const MONTHS: [&str; 12] = [
                    "janvier",
                    "février",
                    "mars",
                    "avril",
                    "mai",
                    "juin",
                    "juillet",
                    "août",
                    "septembre",
                    "octobre",
                    "novembre",
                    "décembre",
                ];
                let weekday = WEEKDAYS[local.weekday().num_days_from_monday() as usize];
                if is_weekdays {
                    return weekday.to_owned();
                }
                let day = match local.day() {
                    1 => "1er".to_owned(),
                    d => d.to_string(),
                };
                format!(
                    "{} {} {} {}",
                    weekday,
                    day,
                    MONTHS[local.month0() as usize],
                    local.year()
                )
            }
        }
    }
}

fn render_email(
    event: &Event,
    changed_names: &[String],
    people: &[Person],
    url: &str,
    today: NaiveDate,
) -> Email {
    let lang = Lang::from_code(event.notification_language.as_deref());
    let colon = lang.colon();
    let tz: Tz = event.timezone.parse().unwrap_or(Tz::UTC);
    let is_weekdays = event.times.first().map(|t| t.len() == 6).unwrap_or(false);
    // Weekday events are anchored to the current week (Sunday first), like the frontend
    let week_start = today - ChronoDuration::days(today.weekday().num_days_from_sunday() as i64);
    let parse = |s: &str| parse_slot(s, tz, week_start);

    let mut respondents: Vec<&Person> = people
        .iter()
        .filter(|p| !p.availability.is_empty())
        .collect();
    respondents.sort_by_key(|p| p.created_at);

    // Best times: slots where the most people are available
    let mut counts: BTreeMap<Slot, usize> = BTreeMap::new();
    for person in &respondents {
        for slot in person.availability.iter().filter_map(|s| parse(s)) {
            *counts.entry(slot).or_default() += 1;
        }
    }
    let max = counts.values().copied().max().unwrap_or(0);
    let best_ranges = merge_ranges(
        counts
            .iter()
            .filter(|(_, &c)| c == max && max > 0)
            .map(|(s, _)| *s)
            .collect(),
        is_weekdays,
        lang,
    );

    let subject = lang.subject(changed_names, &event.name);
    let updated = lang.updated(changed_names);

    let person_ranges: Vec<(&str, Vec<Range>)> = respondents
        .iter()
        .map(|p| {
            let mut slots: Vec<Slot> = p.availability.iter().filter_map(|s| parse(s)).collect();
            slots.sort();
            slots.dedup();
            (p.name.as_str(), merge_ranges(slots, is_weekdays, lang))
        })
        .collect();

    let total = respondents.len();
    let best_summary = (max > 0).then(|| lang.best_summary(max, total));

    // Plain text
    let mut text = format!("{}.\n\n", subject);
    text += &format!(
        "{}. {}{}{}\n\n",
        lang.responded(total),
        lang.timezone(),
        colon,
        tz.name()
    );
    if let Some(summary) = &best_summary {
        text += &format!("{} ({})\n", lang.best_times().to_uppercase(), summary);
        for r in best_ranges.iter().take(MAX_BEST_RANGES) {
            text += &format!("  {}{}{}\n", r.group, colon, format_range(r));
        }
        if best_ranges.len() > MAX_BEST_RANGES {
            text += &format!(
                "  ...{}\n",
                lang.and_more(best_ranges.len() - MAX_BEST_RANGES)
            );
        }
        text += "\n";
    }
    text += &format!("{}\n", lang.current_answers().to_uppercase());
    for (name, ranges) in &person_ranges {
        text += &format!("{}\n", name);
        for (group, times) in group_ranges(ranges) {
            text += &format!("  {}{}{}\n", group, colon, times.join(", "));
        }
    }
    text += &format!("\n{}{}{}\n", lang.see_full(), colon, url);
    text += &format!("\n{}\n", lang.footer());

    // HTML
    let mut html = String::from(
        r#"<div style="font-family:Karla,Helvetica,Arial,sans-serif;color:#1a1a1a;max-width:600px;margin:0 auto;">"#,
    );
    html += &format!(
        r#"<h1 style="font-size:22px;margin:0 0 4px;">{}</h1>"#,
        esc(&event.name)
    );
    html += &format!(
        r#"<p style="margin:0 0 20px;color:#555;">{}. {}. {}</p>"#,
        esc(&updated),
        lang.responded(total),
        esc(&lang.times_are_in(tz.name()))
    );
    if let Some(summary) = &best_summary {
        html += &format!(
            r#"<h2 style="font-size:17px;margin:0 0 6px;">{} <span style="font-weight:normal;color:#555;">· {}</span></h2><ul style="margin:0 0 20px;padding-left:20px;">"#,
            lang.best_times(),
            esc(summary)
        );
        for r in best_ranges.iter().take(MAX_BEST_RANGES) {
            html += &format!(
                "<li><strong>{}</strong>{}{}</li>",
                esc(&r.group),
                colon,
                format_range(r)
            );
        }
        if best_ranges.len() > MAX_BEST_RANGES {
            html += &format!(
                "<li>…{}</li>",
                lang.and_more(best_ranges.len() - MAX_BEST_RANGES)
            );
        }
        html += "</ul>";
    }
    html += &format!(
        r#"<h2 style="font-size:17px;margin:0 0 6px;">{}</h2><table cellpadding="6" style="border-collapse:collapse;width:100%;margin:0 0 24px;">"#,
        lang.current_answers()
    );
    for (name, ranges) in &person_ranges {
        let highlighted = changed_names
            .iter()
            .any(|n| n.to_lowercase() == name.to_lowercase());
        html += &format!(
            r#"<tr style="border-top:1px solid #eee;"><td style="vertical-align:top;font-weight:bold;white-space:nowrap;">{}{}</td><td>"#,
            esc(name),
            if highlighted {
                r#" <span style="color:#F79E00;">●</span>"#
            } else {
                ""
            }
        );
        for (group, times) in group_ranges(ranges) {
            html += &format!(
                r#"<div><span style="color:#555;">{}{}</span> {}</div>"#,
                esc(&group),
                colon.trim_end(),
                times.join(", ")
            );
        }
        html += "</td></tr>";
    }
    html += "</table>";
    html += &format!(
        r#"<p><a href="{}" style="display:inline-block;background:#F79E00;color:#fff;text-decoration:none;padding:10px 18px;border-radius:4px;font-weight:bold;">{}</a></p>"#,
        esc(url),
        esc(lang.view_event())
    );
    html += &format!(
        r#"<p style="font-size:12px;color:#888;margin-top:24px;">{}</p></div>"#,
        esc(lang.footer())
    );

    Email {
        subject,
        text,
        html,
    }
}

/// Parse a UTC `HHmm-DDMMYYYY` or `HHmm-d` string into the event's timezone
fn parse_slot(s: &str, tz: Tz, week_start: NaiveDate) -> Option<Slot> {
    let hour: u32 = s.get(0..2)?.parse().ok()?;
    let minute: u32 = s.get(2..4)?.parse().ok()?;
    let time = NaiveTime::from_hms_opt(hour, minute, 0)?;

    let date = match s.len() {
        13 => NaiveDate::from_ymd_opt(
            s.get(9..13)?.parse().ok()?,
            s.get(7..9)?.parse().ok()?,
            s.get(5..7)?.parse().ok()?,
        )?,
        6 => week_start + ChronoDuration::days(s.get(5..6)?.parse::<i64>().ok()?),
        _ => return None,
    };

    let local = tz.from_utc_datetime(&date.and_time(time)).naive_local();
    let sort_key = if s.len() == 6 {
        (local.weekday().num_days_from_sunday() as i64, local.time())
    } else {
        (local.date().num_days_from_ce() as i64, local.time())
    };
    Some(Slot { sort_key, local })
}

/// Merge sorted slots into continuous ranges within the same day
fn merge_ranges(slots: Vec<Slot>, is_weekdays: bool, lang: Lang) -> Vec<Range> {
    let mut ranges: Vec<Range> = Vec::new();
    for slot in slots {
        let group = lang.format_day(slot.local, is_weekdays);
        let slot_end = slot.local + ChronoDuration::minutes(SLOT_MINUTES);
        match ranges.last_mut() {
            Some(last) if last.group == group && last.end == slot.local => last.end = slot_end,
            _ => ranges.push(Range {
                group,
                start: slot.local,
                end: slot_end,
            }),
        }
    }
    ranges
}

/// Group ranges by day, keeping order
fn group_ranges(ranges: &[Range]) -> Vec<(String, Vec<String>)> {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for r in ranges {
        match groups.last_mut() {
            Some((g, times)) if *g == r.group => times.push(format_range(r)),
            _ => groups.push((r.group.clone(), vec![format_range(r)])),
        }
    }
    groups
}

fn format_range(r: &Range) -> String {
    format!("{}–{}", r.start.format("%H:%M"), r.end.format("%H:%M"))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(name: &str, availability: &[&str]) -> Person {
        Person {
            name: name.to_owned(),
            password_hash: None,
            created_at: Utc::now(),
            availability: availability.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn event(times: &[&str], timezone: &str) -> Event {
        Event {
            id: "test-123".to_owned(),
            name: "Team <lunch>".to_owned(),
            created_at: Utc::now(),
            visited_at: Utc::now(),
            times: times.iter().map(|s| s.to_string()).collect(),
            timezone: timezone.to_owned(),
            notification_email: Some("me@example.com".to_owned()),
            notification_language: None,
        }
    }

    #[test]
    fn renders_specific_dates_in_event_timezone() {
        // 08:00-09:00 UTC on 14 July 2025 is 10:00-11:00 in Paris (CEST)
        let e = event(&["0800-14072025"], "Europe/Paris");
        let people = vec![
            person(
                "Alice",
                &[
                    "0800-14072025",
                    "0815-14072025",
                    "0830-14072025",
                    "0845-14072025",
                ],
            ),
            person("Bob", &["0830-14072025", "0845-14072025"]),
        ];
        let email = render_email(
            &e,
            &["Bob".to_owned()],
            &people,
            "http://x/test-123",
            NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(),
        );

        assert_eq!(
            email.subject,
            "Bob updated their availability for Team <lunch>"
        );
        assert!(email
            .text
            .contains("Alice\n  Monday 14 July 2025: 10:00–11:00"));
        assert!(email.text.contains(
            "BEST TIMES (Everyone (2) is available)\n  Monday 14 July 2025: 10:30–11:00"
        ));
        // User input is escaped in HTML
        assert!(email.html.contains("Team &lt;lunch&gt;"));
        assert!(!email.html.contains("<lunch>"));
    }

    #[test]
    fn renders_weekdays_shifted_by_timezone() {
        // 23:00 UTC Sunday (d=0) is Monday 09:00 in Sydney (AEST, UTC+10)
        let e = event(&["2300-0"], "Australia/Sydney");
        let people = vec![person("Carol", &["2300-0", "2315-0"])];
        let email = render_email(
            &e,
            &["Carol".to_owned()],
            &people,
            "http://x",
            NaiveDate::from_ymd_opt(2025, 7, 9).unwrap(),
        );
        assert!(
            email.text.contains("Carol\n  Monday: 09:00–09:30"),
            "{}",
            email.text
        );
    }

    #[test]
    fn renders_in_french() {
        let mut e = event(&["0800-01092025"], "Europe/Paris");
        e.notification_language = Some("fr".to_owned());
        let people = vec![
            person("Alice", &["0800-01092025", "0815-01092025"]),
            person("Bob", &["0800-01092025"]),
            person("Chloé", &["0900-01092025"]),
        ];
        let names = vec!["Bob".to_owned(), "Chloé".to_owned()];
        let email = render_email(&e, &names, &people, "http://x", Utc::now().date_naive());

        assert_eq!(
            email.subject,
            "Bob et Chloé ont mis à jour leurs disponibilités pour Team <lunch>"
        );
        assert!(email
            .text
            .contains("3 personnes ont répondu jusqu'à présent. Fuseau horaire : Europe/Paris"));
        assert!(email.text.contains("MEILLEURS CRÉNEAUX (2 personnes disponibles sur 3)\n  lundi 1er septembre 2025 : 10:00–10:15"), "{}", email.text);
        assert!(email
            .text
            .contains("Alice\n  lundi 1er septembre 2025 : 10:00–10:30"));
        assert!(email.html.contains("Voir l&#39;événement"));
    }

    #[test]
    fn language_falls_back_to_english() {
        assert_eq!(Lang::from_code(Some("fr-FR")), Lang::Fr);
        assert_eq!(Lang::from_code(Some("de")), Lang::En);
        assert_eq!(Lang::from_code(None), Lang::En);
    }

    #[test]
    fn skips_people_without_availability() {
        let e = event(&["0800-14072025"], "UTC");
        let people = vec![person("Alice", &["0800-14072025"]), person("Empty", &[])];
        let email = render_email(
            &e,
            &["Alice".to_owned()],
            &people,
            "http://x",
            Utc::now().date_naive(),
        );
        assert!(email.text.contains("1 person has responded"));
        assert!(!email.text.contains("Empty"));
    }

    #[test]
    fn debounces_changes_per_event() {
        let notifier = Notifier {
            mailer: None,
            delay: Duration::from_secs(0),
            frontend_url: String::new(),
            pending: Default::default(),
        };
        let g1 = notifier.record_change("e", "Alice");
        let g2 = notifier.record_change("e", "alice");
        let g3 = notifier.record_change("e", "Bob");
        assert_eq!(notifier.take_if_current("e", g1), None);
        assert_eq!(notifier.take_if_current("e", g2), None);
        assert_eq!(
            notifier.take_if_current("e", g3),
            Some(vec!["Alice".to_owned(), "Bob".to_owned()])
        );
        assert_eq!(notifier.take_if_current("e", g3), None);
    }
}
