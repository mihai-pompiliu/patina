//! USB descriptor structures, types, and constants.
//!
//! ## License
//!
//! Copyright (c) Microsoft Corporation.
//!
//! SPDX-License-Identifier: Apache-2.0
//!

/// Direction of USB data transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub enum EfiUsbDataDirection {
    /// Data flows from device to host.
    DataIn = 0,
    /// Data flows from host to device.
    DataOut = 1,
    /// No data phase.
    NoData = 2,
}

/// USB device request structure (SETUP packet).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EfiUsbDeviceRequest {
    /// Identifies the characteristics of the specific request.
    pub request_type: u8,
    /// Specifies the particular request.
    pub request: u8,
    /// Request-specific parameter.
    pub value: u16,
    /// Request-specific index.
    pub index: u16,
    /// Number of bytes to transfer if there is a data stage.
    pub length: u16,
}

/// USB descriptor type for configuration.
pub const USB_DESC_TYPE_CONFIG: u8 = 2;
/// USB descriptor type for interface.
pub const USB_DESC_TYPE_INTERFACE: u8 = 4;

/// USB endpoint transfer type mask.
pub const USB_ENDPOINT_XFER_TYPE_MASK: u8 = 0x03;
/// USB endpoint type: interrupt.
pub const USB_ENDPOINT_INTERRUPT: u8 = 0x03;
/// USB endpoint direction: IN.
pub const USB_ENDPOINT_DIR_IN: u8 = 0x80;

/// No USB error.
pub const EFI_USB_NOERROR: u32 = 0x00;
/// USB transfer was not executed.
pub const EFI_USB_ERR_NOTEXECUTE: u32 = 0x01;
/// USB stall error (endpoint halted).
pub const EFI_USB_ERR_STALL: u32 = 0x02;
/// USB data buffer error.
pub const EFI_USB_ERR_BUFFER: u32 = 0x04;
/// USB babble error (device sent more data than expected).
pub const EFI_USB_ERR_BABBLE: u32 = 0x08;
/// USB NAK error (device not ready).
pub const EFI_USB_ERR_NAK: u32 = 0x10;
/// USB CRC error.
pub const EFI_USB_ERR_CRC: u32 = 0x20;
/// USB timeout error.
pub const EFI_USB_ERR_TIMEOUT: u32 = 0x40;
/// USB bit stuffing error.
pub const EFI_USB_ERR_BITSTUFF: u32 = 0x80;
/// USB system error.
pub const EFI_USB_ERR_SYSTEM: u32 = 0x100;

/// USB device descriptor.
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct EfiUsbDeviceDescriptor {
    /// Size of this descriptor in bytes.
    pub length: u8,
    /// Descriptor type (USB_DESC_TYPE_DEVICE).
    pub descriptor_type: u8,
    /// USB specification release number in BCD.
    pub bcd_usb: u16,
    /// Class code (assigned by the USB-IF).
    pub device_class: u8,
    /// Subclass code (assigned by the USB-IF).
    pub device_sub_class: u8,
    /// Protocol code (assigned by the USB-IF).
    pub device_protocol: u8,
    /// Maximum packet size for endpoint zero.
    pub max_packet_size0: u8,
    /// Vendor ID (assigned by the USB-IF).
    pub id_vendor: u16,
    /// Product ID (assigned by the manufacturer).
    pub id_product: u16,
    /// Device release number in BCD.
    pub bcd_device: u16,
    /// Index of string descriptor describing manufacturer.
    pub str_manufacturer: u8,
    /// Index of string descriptor describing product.
    pub str_product: u8,
    /// Index of string descriptor describing device serial number.
    pub str_serial_number: u8,
    /// Number of possible configurations.
    pub num_configurations: u8,
}

/// USB interface descriptor.
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct EfiUsbInterfaceDescriptor {
    /// Size of this descriptor in bytes.
    pub length: u8,
    /// Descriptor type (interface).
    pub descriptor_type: u8,
    /// Number of this interface.
    pub interface_number: u8,
    /// Value used to select this alternate setting.
    pub alternate_setting: u8,
    /// Number of endpoints used by this interface.
    pub num_endpoints: u8,
    /// Class code assigned by the USB-IF.
    pub interface_class: u8,
    /// Sub-class code assigned by the USB-IF.
    pub interface_sub_class: u8,
    /// Protocol code assigned by the USB-IF.
    pub interface_protocol: u8,
    /// Index of string descriptor describing this interface.
    pub interface: u8,
}

/// USB endpoint descriptor.
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct EfiUsbEndpointDescriptor {
    /// Size of this descriptor in bytes.
    pub length: u8,
    /// Descriptor type (endpoint).
    pub descriptor_type: u8,
    /// The address of the endpoint on the USB device.
    pub endpoint_address: u8,
    /// Endpoint attributes (transfer type, sync type, usage type).
    pub attributes: u8,
    /// Maximum packet size this endpoint is capable of sending or receiving.
    pub max_packet_size: u16,
    /// Interval for polling endpoint for data transfers.
    pub interval: u8,
}

/// USB configuration descriptor.
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct EfiUsbConfigDescriptor {
    /// Size of this descriptor in bytes.
    pub length: u8,
    /// Descriptor type (configuration).
    pub descriptor_type: u8,
    /// Total length of data returned for this configuration.
    pub total_length: u16,
    /// Number of interfaces supported by this configuration.
    pub num_interfaces: u8,
    /// Value to use as an argument to SetConfiguration to select this configuration.
    pub configuration_value: u8,
    /// Index of string descriptor describing this configuration.
    pub configuration: u8,
    /// Configuration attributes (self-powered, remote wakeup, etc.).
    pub attributes: u8,
    /// Maximum power consumption in 2mA units.
    pub max_power: u8,
}

/// Common header for USB descriptors.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct UsbDescHead {
    /// Size of this descriptor in bytes.
    pub len: u8,
    /// Descriptor type identifier.
    pub desc_type: u8,
}
