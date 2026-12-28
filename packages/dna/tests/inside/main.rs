//! What is in a view and what is seen in it, (store#K61 to K73, R1192 to R1214). Each case is
//! asked of the functions in `ask::inside`, of those in `ask::within` that find the same fast, and of the model beside this file,
//! which shares nothing with them.
//!
//! `VIEW_WORLDS=3000` tries more random worlds than a test run does, and `VIEW_THREADS=8` more of them at once.

mod boundary;
mod cases;
mod kinds;
mod laws;
mod long;
mod model;
mod now;
mod random;
mod rows;
mod world;
