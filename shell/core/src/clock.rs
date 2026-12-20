use chrono::NaiveDateTime;

/// ("14:05", "dim. 20 déc.")
const JOURS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
const JOURS_C: [&str; 7] = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
const MOIS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
const MOIS_C: [&str; 12] = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];

pub fn format_fr(dt: NaiveDateTime) -> (String, String) {
    use chrono::{Datelike, Timelike};
    let wd = dt.weekday().num_days_from_monday() as usize;
    (
        format!("{:02}:{:02}", dt.hour(), dt.minute()),
        format!("{} {} {}", JOURS_C[wd], dt.day(), MOIS_C[dt.month0() as usize]),
    )
}
/// "dimanche 20 décembre 2026"
pub fn long_date_fr(dt: NaiveDateTime) -> String {
    use chrono::Datelike;
    let wd = dt.weekday().num_days_from_monday() as usize;
    format!("{} {} {} {}", JOURS[wd], dt.day(), MOIS[dt.month0() as usize], dt.year())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn french() {
        let dt = chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap().and_hms_opt(14, 5, 9).unwrap();
        assert_eq!(format_fr(dt), ("14:05".to_string(), "dim. 20 déc.".to_string()));
        assert_eq!(long_date_fr(dt), "dimanche 20 décembre 2026");
        let dt = chrono::NaiveDate::from_ymd_opt(2027, 2, 1).unwrap().and_hms_opt(9, 0, 0).unwrap();
        assert_eq!(format_fr(dt), ("09:00".to_string(), "lun. 1 févr.".to_string()));
    }
}
