//! 예약 동기화의 네트워크 재시도다.

use std::time::Duration;

use crate::gist::GistError;
use crate::i18n::{self, Lang};

pub const RETRY_DELAYS: [Duration; 3] = [
    Duration::from_secs(30),
    Duration::from_secs(120),
    Duration::from_secs(300),
];

/// 네트워크 오류일 때만 다음 대기 시간만큼 쉰 뒤 다시 시도한다.
pub fn with_retry<T>(
    delays: &[Duration],
    sleep: impl FnMut(Duration),
    log: impl FnMut(String),
    op: impl FnMut() -> Result<T, GistError>,
) -> Result<T, GistError> {
    with_retry_in(Lang::Ko, delays, sleep, log, op)
}

pub fn with_retry_in<T>(
    lang: Lang,
    delays: &[Duration],
    mut sleep: impl FnMut(Duration),
    mut log: impl FnMut(String),
    mut op: impl FnMut() -> Result<T, GistError>,
) -> Result<T, GistError> {
    for (index, &delay) in delays.iter().enumerate() {
        match op() {
            Err(GistError::Network(error)) => {
                log(i18n::retry(
                    lang,
                    delay.as_secs(),
                    index + 1,
                    RETRY_DELAYS.len(),
                    &error,
                ));
                sleep(delay);
            }
            result => return result,
        }
    }
    op()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_network_then_succeeds() {
        let mut results = [
            Err(GistError::Network("timeout".into())),
            Err(GistError::Network("connection lost".into())),
            Ok(42),
        ]
        .into_iter();
        let mut waits = Vec::new();
        let mut messages = Vec::new();

        let value = with_retry(
            &RETRY_DELAYS,
            |delay| waits.push(delay),
            |message| messages.push(message),
            || results.next().unwrap(),
        )
        .unwrap();

        assert_eq!(value, 42);
        assert_eq!(waits, [30, 120].map(Duration::from_secs));
        assert_eq!(
            messages,
            [
                "네트워크 오류로 30초 뒤 다시 시도합니다 (1/3): timeout",
                "네트워크 오류로 120초 뒤 다시 시도합니다 (2/3): connection lost",
            ]
        );
    }

    #[test]
    fn gives_up_after_three() {
        let mut calls = 0;
        let mut waits = Vec::new();
        let result = with_retry(
            &RETRY_DELAYS,
            |delay| waits.push(delay),
            |_| {},
            || {
                calls += 1;
                Err::<(), _>(GistError::Network(calls.to_string()))
            },
        );

        assert_eq!(calls, 4);
        assert_eq!(waits, [30, 120, 300].map(Duration::from_secs));
        assert!(matches!(result, Err(GistError::Network(message)) if message == "4"));
    }

    #[test]
    fn no_retry_on_unauthorized() {
        let mut calls = 0;
        let result = with_retry(
            &RETRY_DELAYS,
            |_| panic!("인증 오류는 대기하지 않는다."),
            |_| panic!("인증 오류는 재시도를 기록하지 않는다."),
            || {
                calls += 1;
                Err::<(), _>(GistError::Unauthorized)
            },
        );

        assert_eq!(calls, 1);
        assert!(matches!(result, Err(GistError::Unauthorized)));
    }

    #[test]
    fn no_retry_on_not_found() {
        let mut calls = 0;
        let result = with_retry(
            &RETRY_DELAYS,
            |_| panic!("없는 gist를 다시 요청하지 않는다."),
            |_| panic!("없는 gist의 재시도를 기록하지 않는다."),
            || {
                calls += 1;
                Err::<(), _>(GistError::NotFound)
            },
        );

        assert_eq!(calls, 1);
        assert!(matches!(result, Err(GistError::NotFound)));
    }

    #[test]
    fn empty_delays_means_no_retry() {
        let mut calls = 0;
        let result = with_retry(
            &[],
            |_| panic!("직접 실행은 대기하지 않는다."),
            |_| panic!("직접 실행은 재시도를 기록하지 않는다."),
            || {
                calls += 1;
                Err::<(), _>(GistError::Network("timeout".into()))
            },
        );

        assert_eq!(calls, 1);
        assert!(matches!(result, Err(GistError::Network(message)) if message == "timeout"));
    }
}
