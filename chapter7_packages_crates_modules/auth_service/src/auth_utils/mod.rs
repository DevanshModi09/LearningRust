
pub fn login(creds: self::models::Credentials) {
    crate::database::get_user(creds)
}
fn logout(creds: self::models::Credentials) {
    //Logout the user
}
pub mod models;
