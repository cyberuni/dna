//! What is in a view and what is seen in it, as the new views will have it (store#K61 to K66, R1192 to R1203). Each case is
//! asked of the functions in `ask::inside` and `ask::within`, and of the model beside this file, which shares nothing with them.
//!
//! No command and no request uses the definition yet. DNA has no word yet for taking something out,
//! so the tests use an ordinary datum as that role.
//!
//! `VIEW_WORLDS=5000` tries more random worlds than a test run does.

mod cases;
mod long;
mod model;
mod random;
mod rows;
mod world;
