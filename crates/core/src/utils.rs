// TODO реализовать функцию проверки занятого порта!



// ERROR
// use std::io;
// use thiserror::Error;
//
// #[derive(Error, Debug)]
// pub enum AppError {
//     #[error("err sys proxy: {0}")]
//     Sysproxy(#[from] sysproxy::Error),
//
//     #[error("err xray-core: {0}")]
//     Xray(#[from] io::Error),
// }
//
// type Result<T> = std::result::Result<T, AppError>;