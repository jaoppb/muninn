//! The composition root of Muninn: the HTTP router, its error bodies and the server's life cycle.

pub mod app;
pub mod bank_directory;
pub mod card_banks;
pub mod cards;
pub mod charges;
pub mod cli;
pub mod compression;
pub mod days;
pub mod edge;
pub mod entries;
pub mod error;
pub mod gate;
pub mod health;
pub mod interest;
pub mod layers;
pub mod money_views;
pub mod movements;
pub mod openapi;
pub mod operator;
pub mod read_models;
pub mod recurrences;
pub mod router;
pub mod serve;
pub mod startup;
pub mod transfers;
pub mod web;
