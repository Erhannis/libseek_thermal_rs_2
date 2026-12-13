use std::{mem::DropGuard, time::Duration};
use byte_slice_cast::AsMutByteSlice;
use log::{debug, error};
use rusb::{Context, Device, DeviceHandle, Direction, GlobalContext};

pub enum DeviceCommand {
     BEGIN_MEMORY_WRITE              = 82,
     COMPLETE_MEMORY_WRITE           = 81,
     GET_BIT_DATA                    = 59,
     GET_CURRENT_COMMAND_ARRAY       = 68,
     GET_DATA_PAGE                   = 65,
     GET_DEFAULT_COMMAND_ARRAY       = 71,
     GET_ERROR_CODE                  = 53,
     GET_FACTORY_SETTINGS            = 88,
     GET_FIRMWARE_INFO               = 78,
     GET_IMAGE_PROCESSING_MODE       = 63,
     GET_OPERATION_MODE              = 61,
     GET_RDAC_ARRAY                  = 77,
     GET_SHUTTER_POLARITY            = 57,
     GET_VDAC_ARRAY                  = 74,
     READ_CHIP_ID                    = 54,
     RESET_DEVICE                    = 89,
     SET_BIT_DATA_OFFSET             = 58,
     SET_CURRENT_COMMAND_ARRAY       = 67,
     SET_CURRENT_COMMAND_ARRAY_SIZE  = 66,
     SET_DATA_PAGE                   = 64,
     SET_DEFAULT_COMMAND_ARRAY       = 70,
     SET_DEFAULT_COMMAND_ARRAY_SIZE  = 69,
     SET_FACTORY_SETTINGS            = 87,
     SET_FACTORY_SETTINGS_FEATURES   = 86,
     SET_FIRMWARE_INFO_FEATURES      = 85,
     SET_IMAGE_PROCESSING_MODE       = 62,
     SET_OPERATION_MODE              = 60,
     SET_RDAC_ARRAY                  = 76,
     SET_RDAC_ARRAY_OFFSET_AND_ITEMS = 75,
     SET_SHUTTER_POLARITY            = 56,
     SET_VDAC_ARRAY                  = 73,
     SET_VDAC_ARRAY_OFFSET_AND_ITEMS = 72,
     START_GET_IMAGE_TRANSFER        = 83,
     TARGET_PLATFORM                 = 84,
     TOGGLE_SHUTTER                  = 55,
     UPLOAD_FIRMWARE_ROW_SIZE        = 79,
     WRITE_MEMORY_DATA               = 80,
}

//THINK Should I do Result instead of bool?

pub trait SeekDevice {
// public:
    /*
     *  Constructor
     *  vendor_id:  usb vendor id
     *  product_id: usb product id
     *  timeout:    (=500) timeout usb requests
     */
    fn new(vendor_id: u16, product_id: u16, timeout: u32) -> Self;

    //DUMMY Destructor?
    // ~SeekDevice();

    /*
     *  Open usb device interface
     *  Returns true on success
     */
    fn open(&mut self) -> bool;

    /*
     *  Close usb device interface
     */
    fn close(&mut self);

    /*
     *  Return true when usb device is opened
     */
    fn isOpened(&self) -> bool;

    /*
     *  vendor specific requests for setting data
     *  command:    request command
     *  data:       configuration data to send
     *  Returns true on success
     */
    fn request_set(&self, command: DeviceCommand, data: &mut Vec<u8>) -> bool;

    /*
     *  vendor specific requests for getting data
     *  command:    request command
     *  data:       will be filled with retrieved configuration data
     *  Returns true on success
     */
    fn request_get(&self, command: DeviceCommand, data: &mut Vec<u8>) -> bool;

    /*
     *  get a raw camera frame previously requested
     *  buffer:         buffer to store the received frame
     *  size:           number of uint16_t words the buffer can hold
     *  request_size:   number of bytes to request in each read
     *  Returns true on success
     */
    fn fetch_frame(&self, buffer: &mut Vec<u16>, size: usize, request_size: usize) -> bool;

// private: //CHECK
    // m_vendor_id: i32;
    // m_product_id: i32;
    // m_timeout: i32;
    // m_is_opened: bool;

    // m_ctx: &libusb_context;
    // m_handle: &libusb_device_handle;

    fn open_device(&mut self) -> bool;
    fn control_transfer(&self, direction: Direction, req: u8, value: u16, index: u16, data: &mut Vec<u8>) -> bool;
    fn correct_endianness(buffer: &mut Vec<u16>, size: usize);
}

struct libusb_context;
struct libusb_device_handle;

struct SeekDevice_s {
    m_vendor_id: u16,
    m_product_id: u16,
    m_timeout: u32,
    m_is_opened: bool,

    m_handle: Option<DeviceHandle<GlobalContext>>,
}

impl <'a> Drop for SeekDevice_s {
    fn drop(&mut self) {
        self.close();
    }
}

impl SeekDevice for SeekDevice_s {
    fn new(vendor_id: u16, product_id: u16, timeout: u32) -> Self {
        SeekDevice_s {
            m_vendor_id: vendor_id,
            m_product_id: product_id,
            m_timeout: timeout,
            m_is_opened: false,
            // m_ctx: None,
            m_handle: None,
        }
    }

    fn open(&mut self) -> bool {
        let mut res: i32;
        let mut bConfigurationValue: u8;


        if (self.m_handle.is_some()) {
            error!("Error: SeekDevice already opened\n");
            return false;
        }

        // let _cleanup = DropGuard::new((), |_| {
        //     self.close();
        // });

        if !self.open_device() {
            self.close();
            return false;
        }

        let handle = match &self.m_handle {
            Some(h) => h,
            None => {
                error!("Device handle is still null");
                self.close();
                return false;
            },
        };


        bConfigurationValue = match handle.active_configuration() {
            Ok(ac) => ac,
            Err(e) => {
                error!("active_configuration failed");
                self.close();
                return false;
            },
        };
        debug!("bConfigurationValue : {bConfigurationValue}\n");

        if bConfigurationValue != 1 {
            match handle.set_active_configuration(1) {
                Ok(_) => (),
                Err(e) => {
                    error!("set_active_configuration failed");
                    self.close();
                    return false;
                },
            }
        }

        match handle.claim_interface(0) {
            Ok(_) => (),
            Err(e) => {
                error!("claim_interface failed");
                self.close();
                return false;
            },
        }

        // DropGuard::<(), _>::dismiss(_cleanup);

        self.m_is_opened = true;

        return true;
    }

    fn close(&mut self) {
        //CHECK You know, it's possible this stuff isn't actually necessary?

        // match self.m_handle {
        //     Some(handle) => {
        //         handle.release_interface(0)?;
                
        //         libusb_close(m_handle);                 /* revert open */
        //         m_handle = NULL;
        //     },
        //     None => (),
        // }
        // if (self.m_handle) {
        // }

        // if (m_ctx != NULL) {
        //     libusb_exit(m_ctx);                     /* revert exit */
        //     m_ctx = NULL;
        // }

        self.m_is_opened = false;
    }

    fn isOpened(&self) -> bool {
        return self.m_is_opened;
    }

    fn request_set(&self, command: DeviceCommand, data: &mut Vec<u8>) -> bool {
        return self.control_transfer(Direction::Out, command as u8, 0, 0, data);
    }

    fn request_get(&self, command: DeviceCommand, data: &mut Vec<u8>) -> bool {
        return self.control_transfer(Direction::In, command as u8, 0, 0, data);
    }

    fn fetch_frame(&self, buffer: &mut Vec<u16>, size: usize, request_size: usize) -> bool {
        let mut todo: usize = size * size_of::<u16>();

        let buf: &mut [u8] = buffer.as_mut_byte_slice();
        let mut done: usize = 0;

        let m_handle: &DeviceHandle<GlobalContext> = match &self.m_handle {
            Some(h) => &h,
            None => return false, //THINK Throw error
        };

        while todo != 0 {
            debug!("Asking for {} B of data at {}\n", request_size, done);
            let actual_length = match m_handle.read_bulk(0x81, &mut buf[done..request_size], Duration::from_millis(self.m_timeout.into())) {
                Ok(n) => n,
                Err(e) => match e {
                    rusb::Error::Timeout => {
                        error!("Error: LIBUSB_ERROR_TIMEOUT\n");
                        0
                    },
                    _ => {
                        error!("Error: bulk transfer failed: {}\n", e);
                        return false;
                    },
                },
            };
            debug!("Actual length {}\n", actual_length);
            todo -= actual_length;
            done += actual_length;
        }
        Self::correct_endianness(buffer, size);

        return true;
    }

    fn open_device(&mut self) -> bool {
        let devs = match rusb::devices() {
            Ok(dls) => dls,
            Err(e) => {
                error!("Error: no devices found: {}\n", e);
                return false;
            },
        };

        debug!("Device Count : {}\n", devs.len());

        let mut dev: Option<Device<GlobalContext>> = None;
        for d in devs.iter() {
            let desc = match d.device_descriptor() {
                Ok(desc) => desc,
                Err(e) => {
                    // I think these get freed automatically
                    // libusb_free_device_list(devs, 1);
                    error!("Error: failed to get device descriptor: {}", e);
                    return false;
                },
            };

            debug!("vendor: {:04x}  product: {:04x}\n", desc.vendor_id(), desc.product_id());

            if desc.vendor_id() == self.m_vendor_id && desc.product_id() == self.m_product_id {
                dev = Some(d);
                break;
            }
        }

        match dev {
            None => {
                // I think these get freed automatically
                // libusb_free_device_list(devs, 1);
                error!("Error: Did not find device {:04x}:{:04x}\n", self.m_vendor_id, self.m_product_id);
                return false;
            },
            Some(dev) => {
                match dev.open() {
                    Ok(dh) => {
                        self.m_handle = Some(dh);
                    },
                    Err(e) => {
                        error!("Error: libusb init failed: {}\n", e);
                        return false;
                    },
                }
            },
        }

        return true;
    }

    fn control_transfer(&self, direction: Direction, req: u8, value: u16, index: u16, data: &mut Vec<u8>) -> bool {
        let bmRequestType = rusb::request_type(direction, rusb::RequestType::Vendor, rusb::Recipient::Interface);

        if data.is_empty() {
            data.reserve(16);
        }
        
        let wLength: usize = data.len();
        let aData: &mut [u8] = data.as_mut_slice();

        // to device
        debug!("ctrl_transfer to/from dev(0x{:x}, 0x{:x}, 0x{:x}, 0x{:x}, {})\n", bmRequestType, req, value, index, wLength);

        let m_handle = match &self.m_handle {
            Some(h) => h,
            None => {
                error!("No handle");
                return false;
            },
        };
        match match direction {
            Direction::Out => {
                // Write
                m_handle.write_control(bmRequestType, req, value, index, aData, Duration::from_millis(self.m_timeout.into()))
            },
            Direction::In => {
                // Read
                m_handle.read_control(bmRequestType, req, value, index, aData, Duration::from_millis(self.m_timeout.into()))
            },
        } {
            Ok(n) => {
                if n != wLength {
                    error!("Error: control transfer returned {} bytes, expected {} bytes", n, wLength);
                    return false;
                }
            },
            Err(e) => {
                error!("Error: control transfer failed: {}", e);
                return false;
            },
        };

        return true;
    }

    fn correct_endianness(buffer: &mut Vec<u16>, size: usize) {
        for i in 0..size {
            buffer[i] = u16::from_le(buffer[i]);
        }
    }
}

