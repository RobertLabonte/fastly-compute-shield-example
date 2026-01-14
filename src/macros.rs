#[macro_export]
macro_rules! retry {
    ($f:expr, $count:expr) => {{
        let mut retries = 0;
        let result = loop {
            let result = $f;
            if result.is_ok() {
                break result;
            } else if retries >= $count {
                break result;
            } else {
                retries += 1;
            }
        };
        result
    }};
    ($f:expr) => {
        retry!($f, 3)
    };
}

#[macro_export]
macro_rules! retry_with_count {
    ($f:expr, $count:expr) => {{
        struct Retry<T, E> {
            result: Result<T, E>,
            retries: usize,
        }
        let mut retries = 0;
        let result = loop {
            let result = $f;
            if result.is_ok() {
                break Retry { result, retries };
            } else if retries >= $count {
                break Retry { result, retries };
            } else {
                retries += 1;
            }
        };
        result
    }};
    ($f:expr) => {
        retry!($f, 3)
    };
}

#[macro_export]
macro_rules! retry_with_sleep {
    ($f:expr, $sleep:expr, $count:expr) => {{
        let mut retries = 0;
        let sleep = core::time::Duration::from_millis($sleep);
        let result = loop {
            let result = $f;
            if result.is_ok() {
                break result;
            } else if retries >= $count {
                break result;
            } else {
                retries += 1;
            }
            std::thread::sleep(sleep);
        };
        result
    }};
    ($f:expr) => {
        retry!($f, 50, 3)
    };
}

#[macro_export]
macro_rules! retry_with_sleep_and_count {
    ($f:expr, $sleep:expr, $count:expr) => {{
        struct Retry<T, E> {
            result: Result<T, E>,
            retries: usize,
        }
        let mut retries = 0;
        let sleep = core::time::Duration::from_millis($sleep);
        let result = loop {
            let result = $f;
            if result.is_ok() {
                break Retry { result, retries };
            } else if retries >= $count {
                break Retry { result, retries };
            } else {
                retries += 1;
            }
            std::thread::sleep(sleep);
        };
        result
    }};
    ($f:expr) => {
        retry!($f, 50, 3)
    };
}

#[macro_export]
macro_rules! retry_with_backoff {
    ($f:expr, $sleep:expr, $exp:expr, $count:expr) => {{
        let mut retries = 0;
        let mut sleep = core::time::Duration::from_millis($sleep);
        let result = loop {
            let result = $f;
            if result.is_ok() {
                break result;
            } else if retries >= $count {
                break result;
            } else {
                retries += 1;
            }
            std::thread::sleep(sleep);
            sleep *= $exp;
        };
        result
    }};
    ($f:expr) => {
        retry!($f, 50, 2, 3)
    };
}

#[macro_export]
macro_rules! retry_with_backoff_and_count {
    ($f:expr, $sleep:expr, $exp:expr, $count:expr) => {{
        struct Retry<T, E> {
            result: Result<T, E>,
            retries: usize,
        }
        let mut retries = 0;
        let mut sleep = core::time::Duration::from_millis($sleep);
        let result = loop {
            let result = $f;
            if result.is_ok() {
                break Retry { result, retries };
            } else if retries >= $count {
                break Retry { result, retries };
            } else {
                retries += 1;
            }
            std::thread::sleep(sleep);
            sleep *= $exp;
        };
        result
    }};
    ($f:expr) => {
        retry!($f, 50, 2, 3)
    };
}
