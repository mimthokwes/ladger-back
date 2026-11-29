use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{
    Decode, Encode, FromRow, MySql, Type,
    encode::IsNull,
    error::BoxDynError,
    mysql::{MySqlTypeInfo, MySqlValueRef},
};

macro_rules! impl_mysql_enum {
    ($name:ident, { $($variant:ident => $str:literal),+ $(,)? }) => {
        impl Type<MySql> for $name {
            fn type_info() -> MySqlTypeInfo {
                <String as Type<MySql>>::type_info()
            }

            fn compatible(ty: &MySqlTypeInfo) -> bool {
                <String as Type<MySql>>::compatible(ty)
            }
        }

        impl<'r> Decode<'r, MySql> for $name {
            fn decode(value: MySqlValueRef<'r>) -> Result<Self, BoxDynError> {
                let s = <String as Decode<'r, MySql>>::decode(value)?;
                match s.as_str() {
                    $($str => Ok(Self::$variant),)+
                    other => Err(format!("Invalid {} value: {other}", stringify!($name)).into()),
                }
            }
        }

        impl<'q> Encode<'q, MySql> for $name {
            fn encode_by_ref(
                &self,
                buf: &mut Vec<u8>,
            ) -> Result<IsNull, BoxDynError> {
                let s = match self {
                    $(Self::$variant => $str,)+
                };
                <&str as Encode<'q, MySql>>::encode_by_ref(&s, buf)
            }
        }
    };
}

// =========================================
// ENUMS
// =========================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Admin,
}

impl_mysql_enum!(Role, {
    User => "user",
    Admin => "admin",
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TxType {
    Buy,
    Sell,
}

impl_mysql_enum!(TxType, {
    Buy => "buy",
    Sell => "sell",
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DocumentCategory {
    Financial,
    Personal,
    Investment,
    Other,
}

impl_mysql_enum!(DocumentCategory, {
    Financial => "FINANCIAL",
    Personal => "PERSONAL",
    Investment => "INVESTMENT",
    Other => "OTHER",
});

// =========================================
// 1. USERS
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: Role,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// =========================================
// 2. WEALTH CATEGORIES
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct WealthCategory {
    pub id: i32,
    pub user_id: i32,
    pub name: String,
    #[sqlx(rename = "type")]
    #[serde(rename = "type")]
    pub category_type: String,
    pub sort_order: i32,
    pub current_amount: Decimal,
}

// =========================================
// 3. WEALTH SNAPSHOTS
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct WealthSnapshot {
    pub id: i32,
    pub user_id: i32,
    pub period: NaiveDate,
}

// =========================================
// 4. SNAPSHOT ITEMS
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotItem {
    pub id: i32,
    pub snapshot_id: i32,
    pub category_id: i32,
    pub amount: Decimal,
}

// =========================================
// 5. MONTHLY CASHFLOWS
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyCashflow {
    pub id: i32,
    pub user_id: i32,
    pub period: NaiveDate,
    pub total_income: Decimal,
    pub total_expense: Decimal,
    pub notes: Option<String>,
}

// =========================================
// 6. INSTRUMENTS
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Instrument {
    pub id: i32,
    pub user_id: i32,
    pub symbol: String,
    pub name: String,
    #[sqlx(rename = "type")]
    #[serde(rename = "type")]
    pub instrument_type: String,
}

// =========================================
// 7. INSTRUMENT TRANSACTIONS
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct InstrumentTx {
    pub id: i32,
    pub instrument_id: i32,
    #[sqlx(rename = "type")]
    #[serde(rename = "type")]
    pub tx_type: TxType,
    pub quantity: Decimal,
    pub price: Decimal,
    pub fee: Decimal,
    pub transaction_date: NaiveDate,
    pub notes: Option<String>,
}

// =========================================
// 8. DOCUMENTS
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: i32,
    pub user_id: i32,
    pub title: String,
    pub description: Option<String>,
    pub category: DocumentCategory,
    pub original_filename: String,
    pub stored_filename: String,
    pub file_path: String,
    pub mime_type: String,
    pub size: i32,
    pub uploaded_at: DateTime<Utc>,
}

// =========================================
// 9. HEALTH PROFILES
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct HealthProfile {
    pub id: i32,
    pub user_id: i32,
    pub birth_date: Option<NaiveDate>,
    pub gender: Option<String>,
    pub blood_type: Option<String>,
    pub height_cm: Decimal,
    pub weight_kg: Decimal,
    pub target_weight_kg: Option<Decimal>,
    pub allergies: Option<String>,
    pub notes: Option<String>,
    pub updated_at: DateTime<Utc>,
}

// =========================================
// 10. HEALTH LOGS
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct HealthLog {
    pub id: i32,
    pub user_id: i32,
    pub logged_at: DateTime<Utc>,
    pub weight_kg: Decimal,
    pub height_cm: Decimal,
    pub bmi: Decimal,
    pub blood_pressure: Option<String>,
    pub heart_rate: Option<i32>,
    pub notes: Option<String>,
}

// =========================================
// 11. HEALTH OBLIGATIONS
// =========================================
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct HealthObligation {
    pub id: i32,
    pub user_id: i32,
    pub title: String,
    pub category: String,
    pub frequency: String,
    pub target_count: i32,
    pub completed_count: i32,
    pub due_date: Option<NaiveDate>,
    pub is_completed: bool,
    pub completed_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
