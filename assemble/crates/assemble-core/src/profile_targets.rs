use crate::error::{Error, Result};
use crate::roles::RoleCatalog;
use serde::{Deserialize, Serialize};

pub const DUPLICATE_TARGET: &str = "You already have this target.";

const STATUSES: [&str; 4] = ["student", "graduate", "career_switcher", "professional"];
const AVATAR_COLORS: [&str; 4] = ["orange", "teal", "yellow", "navy"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileView {
    pub id: String,
    pub display_name: String,
    pub status: String,
    pub avatar_color: String,
    pub weekly_hours: i64,
    pub created_at: String,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInput {
    pub display_name: String,
    pub status: String,
    pub avatar_color: String,
    pub weekly_hours: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetView {
    pub id: String,
    pub profile_id: String,
    pub specialization_id: String,
    pub experience_band: String,
    pub primary_sector: Option<String>,
    pub secondary_sector: Option<String>,
    pub target_date: Option<String>,
    pub position: i64,
    pub created_at: String,
    pub archived_at: Option<String>,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetInput {
    pub specialization_id: String,
    pub experience_band: String,
    pub primary_sector: Option<String>,
    pub secondary_sector: Option<String>,
    pub target_date: Option<String>,
}

pub fn normalize_profile(input: ProfileInput) -> Result<ProfileInput> {
    let display_name = input.display_name.trim().to_string();
    let length = display_name.chars().count();
    if length == 0 || length > 40 {
        return Err(Error::User(
            "Name must be between 1 and 40 characters.".to_string(),
        ));
    }
    if !(1..=40).contains(&input.weekly_hours) {
        return Err(Error::User(
            "Weekly hours must be between 1 and 40.".to_string(),
        ));
    }
    if !STATUSES.contains(&input.status.as_str()) {
        return Err(Error::User("Unknown profile status.".to_string()));
    }
    if !AVATAR_COLORS.contains(&input.avatar_color.as_str()) {
        return Err(Error::User("Unknown avatar color.".to_string()));
    }
    Ok(ProfileInput {
        display_name,
        ..input
    })
}

pub fn validate_target(input: &TargetInput, catalog: &RoleCatalog) -> Result<()> {
    let role = catalog
        .specialization(&input.specialization_id)
        .ok_or_else(|| {
            Error::User(format!(
                "Unknown specialization: {}",
                input.specialization_id
            ))
        })?;
    if !role.view.available {
        return Err(Error::User(format!(
            "Specialization is not available: {}",
            input.specialization_id
        )));
    }
    if !role.view.bands.contains(&input.experience_band) {
        return Err(Error::User(format!(
            "Unsupported experience band: {}",
            input.experience_band
        )));
    }
    if input.secondary_sector.is_some() && input.primary_sector.is_none() {
        return Err(Error::User(
            "Secondary sector requires a primary sector.".to_string(),
        ));
    }
    if let (Some(primary), Some(secondary)) = (&input.primary_sector, &input.secondary_sector) {
        if primary == secondary {
            return Err(Error::User(
                "A sector cannot be selected twice.".to_string(),
            ));
        }
    }
    for sector in [&input.primary_sector, &input.secondary_sector]
        .into_iter()
        .flatten()
    {
        let available = catalog.sector(sector).is_some_and(|value| value.available)
            && role.view.sectors_with_missions.contains(sector);
        if !available {
            return Err(Error::User(format!(
                "Sector is not available for this role: {sector}"
            )));
        }
    }
    if let Some(date) = &input.target_date {
        validate_iso_date(date)?;
    }
    Ok(())
}

pub fn validate_iso_date(value: &str) -> Result<()> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(Error::User("Target date must be YYYY-MM-DD.".to_string()));
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return Err(Error::User("Target date must be YYYY-MM-DD.".to_string()));
    }
    let year: i32 = value[0..4]
        .parse()
        .map_err(|_| Error::User("Target date must be YYYY-MM-DD.".to_string()))?;
    let month: u32 = value[5..7]
        .parse()
        .map_err(|_| Error::User("Target date must be YYYY-MM-DD.".to_string()))?;
    let day: u32 = value[8..10]
        .parse()
        .map_err(|_| Error::User("Target date must be YYYY-MM-DD.".to_string()))?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    if days_in_month == 0 || day == 0 || day > days_in_month {
        return Err(Error::User("Target date is not a valid date.".to_string()));
    }
    Ok(())
}
