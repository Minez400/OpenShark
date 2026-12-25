use hidapi::HidDevice;

/// Minimal raw HID I/O boundary enabling deterministic unit tests (`MockHidIo`) without hardware.
pub trait RawHidIo {
    fn send_feature_report(&self, data: &[u8]) -> Result<(), String>;
    fn get_feature_report(&self, buf: &mut [u8]) -> Result<usize, String>;
    fn write_output(&self, data: &[u8]) -> Result<usize, String>;
    fn read_input_timeout(&self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String>;
}

/// Production Linux `hidraw` implementation backed by `hidapi`.
pub struct LinuxHidrawIo {
    comm: HidDevice,
    listener: Option<HidDevice>,
}

impl LinuxHidrawIo {
    pub fn new(comm: HidDevice, listener: Option<HidDevice>) -> Self {
        Self { comm, listener }
    }
}

impl RawHidIo for LinuxHidrawIo {
    fn send_feature_report(&self, data: &[u8]) -> Result<(), String> {
        self.comm
            .send_feature_report(data)
            .map_err(|e| format!("{e}"))
    }

    fn get_feature_report(&self, buf: &mut [u8]) -> Result<usize, String> {
        self.comm
            .get_feature_report(buf)
            .map_err(|e| format!("{e}"))
    }

    fn write_output(&self, data: &[u8]) -> Result<usize, String> {
        self.comm.write(data).map_err(|e| format!("{e}"))
    }

    fn read_input_timeout(&self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String> {
        let dev = self.listener.as_ref().unwrap_or(&self.comm);
        dev.read_timeout(buf, timeout_ms)
            .map_err(|e| format!("{e}"))
    }
}

#[cfg(test)]
pub mod mock {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, VecDeque};

    use super::RawHidIo;

    /// In-memory mock HID device for clean-room protocol & driver tests in CI.
    #[derive(Default)]
    pub struct MockHidIo {
        pub sent_features: RefCell<Vec<Vec<u8>>>,
        pub sent_outputs: RefCell<Vec<Vec<u8>>>,
        pub feature_responses: RefCell<BTreeMap<u8, Vec<u8>>>,
        pub input_queue: RefCell<VecDeque<Vec<u8>>>,
    }

    impl MockHidIo {
        pub fn with_feature(self, report_id: u8, bytes: Vec<u8>) -> Self {
            self.feature_responses.borrow_mut().insert(report_id, bytes);
            self
        }

        pub fn push_input(&self, bytes: Vec<u8>) {
            self.input_queue.borrow_mut().push_back(bytes);
        }
    }

    impl RawHidIo for MockHidIo {
        fn send_feature_report(&self, data: &[u8]) -> Result<(), String> {
            let rid = data.first().copied().unwrap_or(0);
            self.sent_features.borrow_mut().push(data.to_vec());
            // Auto-emit Beken staging ready or write ACK for smooth driver tests.
            if rid == 0xA0 {
                self.feature_responses
                    .borrow_mut()
                    .insert(0xA0, vec![0xA0, 1, 0, 0, 0, 0, 0, 0]);
            } else if matches!(rid, 0x04 | 0x05 | 0x06 | 0x08 | 0x09 | 0x0C) {
                self.input_queue
                    .borrow_mut()
                    .push_back(vec![0x03, 0x10, 0x50, 0x00, rid]);
            }
            Ok(())
        }

        fn get_feature_report(&self, buf: &mut [u8]) -> Result<usize, String> {
            let rid = buf.first().copied().unwrap_or(0);
            if let Some(resp) = self.feature_responses.borrow().get(&rid) {
                let n = resp.len().min(buf.len());
                buf[..n].copy_from_slice(&resp[..n]);
                Ok(n)
            } else {
                Err(format!("Mock missing feature report 0x{rid:02X}"))
            }
        }

        fn write_output(&self, data: &[u8]) -> Result<usize, String> {
            self.sent_outputs.borrow_mut().push(data.to_vec());
            Ok(data.len())
        }

        fn read_input_timeout(&self, buf: &mut [u8], _timeout_ms: i32) -> Result<usize, String> {
            if let Some(pkt) = self.input_queue.borrow_mut().pop_front() {
                let n = pkt.len().min(buf.len());
                buf[..n].copy_from_slice(&pkt[..n]);
                Ok(n)
            } else {
                Ok(0)
            }
        }
    }
}
