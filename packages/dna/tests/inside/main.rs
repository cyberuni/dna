//! What is in a view and what is seen in it, as the new views will have it (store#K61 to K72, R1192 to R1211). Each case is
//! asked of the functions in `ask::inside` and of the model beside this file, which shares nothing with them.
//!
//! No command and no request uses the definition yet. DNA has no word yet for taking something out,
//! so the tests use an ordinary datum as that role. They keep the view of each recording beside the store too, because DNA
//! records in the only view what names none, and a case may mean none.
//!
//! `VIEW_WORLDS=5000` tries more random worlds than a test run does.

mod boundary;
mod cases;
mod laws;
mod model;
mod now;
mod random;
mod rows;
mod world;
