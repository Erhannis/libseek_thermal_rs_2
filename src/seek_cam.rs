pub trait SeekCam {
// public:
    /*
     *  Initialize the camera
     *  Returns true on success
     */
    fn open() -> bool;

    /*
     *  Returns true when camera is initialized
     */
    fn isOpened() -> bool;

    /*
     *  Close the camera
     */
    fn close();

    /*
     *  Grab a frame
     *  Returns true on success
     */
    fn grab() -> bool;

    /*
     *  Retrieve the last grabbed 14-bit frame
     *  Returns true on success
     */
    fn retrieve(cv::Mat& dst);

    /*
     *  Convert a 14-bit thermal measurement to an
     *  enhanced 8-bit greyscale image for visual inspection
     */
    fn convertToGreyScale(cv::Mat& src, cv::Mat& dst);

    /*
     *  Read grabs and retrieves a frame
     *  Returns true on success
     */
    fn read(cv::Mat& dst) -> bool;

    /*
     *  Get the frame counter value
     */
    fn frame_counter() -> u32;

// protected:

    fn new(vendor_id: u16, product_id: u16, buffer: Vec<u16>, raw_height: usize, raw_width: usize, request_size: usize, cv::Rect roi, ffc_filename: String);
    //DUMMY Destructor?
    // ~SeekCam();

    fn init_cam() -> bool;
    fn frame_id() -> usize;
    fn open_cam() -> bool;
    fn get_frame() -> bool;
    fn print_usb_data(data: &Vec<u8>);
    fn create_dead_pixel_list(cv::Mat frame, cv::Mat& dead_pixel_mask,
                                            std::vector<cv::Point>& dead_pixel_list);
    fn apply_dead_pixel_filter(cv::Mat& src, cv::Mat& dst);
    fn calc_mean_value(cv::Mat& img, cv::Point p, uint32_t dead_pixel_marker) -> u16;

    /*
     *  Variables
     */
    const int m_offset;

    std::string m_ffc_filename;
    bool m_is_opened;
    SeekDevice m_dev;
    uint16_t* m_raw_data;
    size_t m_raw_data_size;
    size_t m_request_size;
    cv::Mat m_raw_frame;
    cv::Mat m_flat_field_calibration_frame;
    cv::Mat m_additional_ffc;
    cv::Mat m_dead_pixel_mask;
    std::vector<cv::Point> m_dead_pixel_list;
};