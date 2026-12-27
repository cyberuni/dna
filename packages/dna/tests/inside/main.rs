//! What is in a view and what is seen in it, as the new views will have it (store#K61 to K72, R1192 to R1211). Each case is
//! asked of the functions in `ask::inside` and of the model beside this file, which shares nothing with them.
//!
//! No command and no request uses the definition yet. DNA has no words yet for the view of a recording and for taking
//! something out, so the tests keep the first beside the store, and use an ordinary datum as the role for the second.
//!
//! `VIEW_WORLDS=3000` tries more random worlds than a test run does, and `VIEW_THREADS=8` more of them at once.

mod boundary;
mod cases;
mod kinds;
mod laws;
mod model;
mod now;
mod random;
mod world;
