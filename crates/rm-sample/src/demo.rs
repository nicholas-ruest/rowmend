//! A fictional subscription-billing cutover.

/// Key column.
pub const KEY: &str = "account";

/// Snapshot taken before both systems were edited.
pub const BASE_CSV: &str = "account,company,plan,status,mrr,seats,region,billing_email
AC-1001,Larkspur Freight,Team,active,480,12,East,ap@larkspur.example
AC-1002,Quillback Labs,Enterprise,active,2400,60,West,billing@quillback.example
AC-1003,Moss & Vale Studio,Starter,active,90,3,East,hello@mossvale.example
AC-1004,Cinder Peak Clinics,Enterprise,active,3100,85,North,finance@cinderpeak.example
AC-1005,Harbor Tern Coffee,Team,active,360,9,West,accounts@harbortern.example
AC-1006,Ninefold Robotics,Team,past_due,520,13,North,ap@ninefold.example
AC-1007,Juniper Row Schools,Enterprise,active,1900,140,East,office@juniperrow.example
AC-1008,Pale Ember Games,Starter,trial,0,4,West,pay@paleember.example
AC-1009,Stoat and Finch Legal,Team,active,440,11,East,billing@stoatfinch.example
AC-1010,Orchard Signal,Starter,active,60,2,North,ops@orchardsignal.example
AC-1011,Blue Hollow Energy,Enterprise,active,4200,110,West,invoices@bluehollow.example
AC-1012,Teasel Foods,Team,cancelled,0,6,East,finance@teasel.example
";

/// Legacy billing export, edited during the migration window.
pub const LEFT_CSV: &str = "AccountID,Company,Tier,State,MRR,Seats,Region,Billing Email
AC-1001,Larkspur Freight,Team,active,520,13,East,ap@larkspur.example
AC-1002,Quillback Labs,Enterprise,active,2650,66,West,billing@quillback.example
AC-1003,Moss & Vale Studio,Starter,cancelled,0,3,East,hello@mossvale.example
AC-1004,Cinder Peak Clinics,Enterprise,active,3100,85,North,AP@cinderpeak.example
AC-1005,Harbor Tern Coffee,Team,active,360,9,West,accounts@harbortern.example
AC-1006,Ninefold Robotics,Team,active,540,15,North,ap@ninefold.example
AC-1007,Juniper Row Schools,Enterprise,active,1900,150,East,office@juniperrow.example
AC-1008,Pale Ember Games,Starter,trial,0,5,West,pay@paleember.example
AC-1009,Stoat and Finch Legal,Team,active,440,11,East,accounts@stoatfinch.example
AC-1010,Orchard Signal,Starter,active,75,2,North,ops@orchardsignal.example
AC-1011,Blue Hollow Energy,Enterprise,active,4200,110,West,invoices@bluehollow.example
AC-1013,Kestrel Yard,Team,active,300,8,North,pay@kestrelyard.example
";

/// New platform export.
pub const RIGHT_JSON: &str = r#"[
{"account":"AC-1001","company":"Larkspur Freight","plan":"Team","status":"active","mrr":560,"seats":14,"region":"East","billing_email":"ap@larkspur.example"},
{"account":"AC-1002","company":"Quillback Labs, Inc.","plan":"Enterprise","status":"active","mrr":2500,"seats":60,"region":"West","billing_email":"billing@quillback.example"},
{"account":"AC-1003","company":"Moss & Vale Studio","plan":"Team","status":"active","mrr":240,"seats":6,"region":"East","billing_email":"hello@mossvale.example"},
{"account":"AC-1004","company":"Cinder Peak Clinics","plan":"Enterprise","status":"active","mrr":3100,"seats":92,"region":"North","billing_email":"payables@cinderpeak.example"},
{"account":"AC-1005","company":"Harbor Tern Coffee Co.","plan":"Team","status":"active","mrr":360,"seats":9,"region":"West","billing_email":"Accounts@harbortern.example"},
{"account":"AC-1006","company":"Ninefold Robotics","plan":"Team","status":"cancelled","mrr":610,"seats":18,"region":"North","billing_email":"ap@ninefold.example"},
{"account":"AC-1007","company":"Juniper Row Schools","plan":"Enterprise","status":"active","mrr":2050,"seats":140,"region":"East","billing_email":"office@juniperrow.example"},
{"account":"AC-1008","company":"Pale Ember Games","plan":"Starter","status":"trial","mrr":0,"seats":6,"region":"West","billing_email":"money@paleember.example"},
{"account":"AC-1009","company":"Stoat & Finch Legal LLP","plan":"Team","status":"active","mrr":440,"seats":11,"region":"East","billing_email":"ledger@stoatfinch.example"},
{"account":"AC-1010","company":"Orchard Signal","plan":"Starter","status":"active","mrr":60,"seats":2,"region":"North","billing_email":"ops@orchardsignal.example"},
{"account":"AC-1011","company":"Blue Hollow Energy","plan":"Enterprise","status":"active","mrr":4350,"seats":112,"region":"West","billing_email":"invoices@bluehollow.example"},
{"account":"AC-1012","company":"Teasel Foods","plan":"Team","status":"active","mrr":180,"seats":6,"region":"East","billing_email":"finance@teasel.example"}
]"#;

/// Column alignment for the legacy export.
pub const MAPPING: &str = "rename AccountID -> account
rename Company -> company
rename Tier -> plan
rename State -> status
rename MRR -> mrr
rename Seats -> seats
rename Region -> region
rename Billing Email -> billing_email
casefold billing_email";

/// Cutover acceptance checks.
pub const CHECKS: &str = "sum mrr where status = \"active\" by region
count where status = \"active\" by plan
max seats where plan = \"Enterprise\"";

/// A starting rule set.
pub const RULES: &str =
    "# sides holds each export's value: \"left\" legacy, \"right\" new, \"base\" snapshot.
def resolve(key, column, sides):
    if column in (\"company\", \"billing_email\", \"mrr\"):
        return \"right\"
    return None
";
