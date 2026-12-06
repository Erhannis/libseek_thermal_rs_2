use std::mem::DropGuard;
use log::{debug, error};
use rusb::{Context, DeviceHandle};

enum DeviceCommand {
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

trait SeekDevice {
// public:
    /*
     *  Constructor
     *  vendor_id:  usb vendor id
     *  product_id: usb product id
     *  timeout:    (=500) timeout usb requests
     */
    fn new(vendor_id: i32, product_id: i32, timeout: i32) -> Self;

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
    fn request_set(command: DeviceCommand, data: &Vec<u8>) -> bool;

    /*
     *  vendor specific requests for getting data
     *  command:    request command
     *  data:       will be filled with retrieved configuration data
     *  Returns true on success
     */
    fn request_get(command: DeviceCommand, data: &Vec<u8>) -> bool;

    /*
     *  get a raw camera frame previously requested
     *  buffer:         buffer to store the received frame
     *  size:           number of uint16_t words the buffer can hold
     *  request_size:   number of bytes to request in each read
     *  Returns true on success
     */
    fn fetch_frame(buffer: &Vec<u16>, size: usize, request_size: usize) -> bool;

// private: //CHECK
    // m_vendor_id: i32;
    // m_product_id: i32;
    // m_timeout: i32;
    // m_is_opened: bool;

    // m_ctx: &libusb_context;
    // m_handle: &libusb_device_handle;

    fn open_device(&mut self) -> bool;
    fn control_transfer(direction: bool, req: u8, value: u16, index: u16, data: &Vec<u8>) -> bool;
    fn correct_endianness(buffer: &Vec<u16>, size: usize);
}

struct libusb_context;
struct libusb_device_handle;

struct SeekDevice_s<'a> {
    m_vendor_id: i32,
    m_product_id: i32,
    m_timeout: i32,
    m_is_opened: bool,

    // m_ctx: Option<&'a Context>,
    m_handle: Option<&'a DeviceHandle<Context>>,
}

impl <'a> Drop for SeekDevice_s<'a> {
    fn drop(&mut self) {
        self.close();
    }
}

impl <'a> SeekDevice for SeekDevice_s<'a> {
    fn new(vendor_id: i32, product_id: i32, timeout: i32) -> Self {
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

        let _cleanup = DropGuard::new((), |_| {
            self.close();
        });

        if !self.open_device() {
            self.close();
            return false;
        }

        let handle = self.m_handle.ok_or(Err("Device handle is still null"))?;


        bConfigurationValue = handle.active_configuration()?;
        debug!("bConfigurationValue : {bConfigurationValue}\n");

        if bConfigurationValue != 1 {
            handle.set_active_configuration(1)?;
        }

        handle.claim_interface(0)?;

        self.m_is_opened = true;

        DropGuard::<(), _>::dismiss(_cleanup);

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

    fn request_set(command: DeviceCommand, data: &Vec<u8>) -> bool {
        return control_transfer(0, command, 0, 0, data);
    }

    fn request_get(command: DeviceCommand, data: &Vec<u8>) -> bool {
        return control_transfer(1, command, 0, 0, data);
    }

    fn fetch_frame(uint16_t* buffer, std::size_t size, std::size_t request_size) -> bool {
        int res;
        int actual_length;
        int todo = size * sizeof(uint16_t);
        uint8_t* buf = reinterpret_cast<uint8_t*>(buffer);
        int done = 0;

        while (todo != 0) {
            debug("Asking for %d B of data at %d\n", request_size, done);
            res = libusb_bulk_transfer(m_handle, 0x81, &buf[done], request_size, &actual_length, m_timeout);
            if (res == LIBUSB_ERROR_TIMEOUT)
            {
                error("Error: LIBUSB_ERROR_TIMEOUT\n");
            } else if (res != 0) {
                error("Error: bulk transfer failed: %s\n", libusb_error_name(res));
                return false;
            }
            debug("Actual length %d\n", actual_length);
            todo -= actual_length;
            done += actual_length;
        }
        correct_endianness(buffer, size);

        return true;
    }
}

/*


bool SeekDevice::open_device()
{
    int res;
    int idx_dev;
    int cnt;
    bool found = false;
    struct libusb_device **devs;
    struct libusb_device_descriptor desc;

    cnt = libusb_get_device_list(m_ctx, &devs);
    if (cnt < 0) {
        error("Error: no devices found: %s\n", libusb_error_name(cnt));
        return false;
    }

    debug("Device Count : %d\n", cnt);

    for (idx_dev = 0; idx_dev < cnt; idx_dev++) {
        res = libusb_get_device_descriptor(devs[idx_dev], &desc);
        if (res < 0) {
            libusb_free_device_list(devs, 1);
            error("Error: failed to get device descriptor: %s\n", libusb_error_name(res));
            return false;
        }

        debug("vendor: %x  product: %x\n", desc.idVendor, desc.idProduct);

        if (desc.idVendor == m_vendor_id && desc.idProduct == m_product_id) {
            found = true;
            break;
        }
    }

    if (!found) {
        libusb_free_device_list(devs, 1);
        error("Error: Did not found device %04x:%04x\n", m_vendor_id, m_product_id);
        return false;
    }

    res = libusb_open(devs[idx_dev], &m_handle);
    libusb_free_device_list(devs, 1);

    if (res < 0) {
        error("Error: libusb init failed: %s\n", libusb_error_name(res));
        return false;
    }

    return true;
}


bool SeekDevice::control_transfer(bool direction, uint8_t req, uint16_t value, uint16_t index, std::vector<uint8_t>& data)
{
    int res;
    uint8_t bmRequestType = (direction ? LIBUSB_ENDPOINT_IN : LIBUSB_ENDPOINT_OUT)
                            | LIBUSB_REQUEST_TYPE_VENDOR | LIBUSB_RECIPIENT_INTERFACE;
    if (data.size() == 0) {
        data.reserve(16);
    }
    
    uint8_t* aData = data.data();
    uint16_t wLength = data.size();

    // to device
    debug("ctrl_transfer to/from dev(0x%x, 0x%x, 0x%x, 0x%x, %d)\n",
                    bmRequestType, req, value, index, wLength);

    res = libusb_control_transfer(m_handle, bmRequestType, req, value, index, aData, wLength, m_timeout);

    if (res < 0) {
        error("Error: control transfer failed: %s\n", libusb_error_name(res));
        return false;
    }

    if (res != wLength) {
        error("Error: control transfer returned %d bytes, expected %d bytes\n", res, wLength);
        return false;
    }

    return true;
}

void SeekDevice::correct_endianness(uint16_t* buffer, std::size_t size)
{
    std::size_t i;

    for (i=0; i<size; i++) {
        buffer[i] = le16toh(buffer[i]);
    }
}

*/