//! USB IO protocol FFI types and descriptor structures.
//!
//! Defines the `EFI_USB_IO_PROTOCOL` interface and associated USB descriptor
//! types needed to interact with USB devices.
//!
//! The underlying protocol is defined in the UEFI Specification version 2.11,
//! Chapter 17.2.4 (USB I/O Protocol).
//!
//! ## License
//!
//! Copyright (c) Microsoft Corporation.
//!
//! SPDX-License-Identifier: Apache-2.0
//!
pub mod types;

use core::ffi::c_void;

use r_efi::efi;

use self::types::{
    EfiUsbConfigDescriptor, EfiUsbDataDirection, EfiUsbDeviceDescriptor, EfiUsbDeviceRequest, EfiUsbEndpointDescriptor,
    EfiUsbInterfaceDescriptor,
};

/// USB IO protocol GUID: 2B2F68D6-0CD2-44CF-8E8B-BBA20B1B5B75
pub const USB_IO_PROTOCOL_GUID: crate::BinaryGuid =
    crate::BinaryGuid::from_string("2B2F68D6-0CD2-44CF-8E8B-BBA20B1B5B75");

/// Callback for async USB transfers (interrupt and isochronous).
pub type EfiAsyncUsbTransferCallback =
    unsafe extern "efiapi" fn(data: *mut c_void, data_length: usize, context: *mut c_void, status: u32) -> efi::Status;

/// The EFI_USB_IO_PROTOCOL FFI interface.
///
/// Provides services to manage and communicate with USB devices.
#[repr(C)]
pub struct EfiUsbIoProtocol {
    /// Manages a USB device with a control transfer pipe. A control transfer is
    /// typically used to perform device initialization and configuration.
    pub usb_control_transfer: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        request: *const EfiUsbDeviceRequest,
        direction: EfiUsbDataDirection,
        timeout: u32,
        data: *mut c_void,
        data_length: usize,
        status: *mut u32,
    ) -> efi::Status,
    /// Manages a USB device with the bulk transfer pipe. Bulk Transfers are
    /// typically used to transfer large amounts of data to/from USB devices.
    pub usb_bulk_transfer: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        device_endpoint: u8,
        data: *mut c_void,
        data_length: *mut usize,
        timeout: usize,
        status: *mut u32,
    ) -> efi::Status,
    /// Manages a USB device with an asynchronous interrupt transfer pipe.
    /// Typically used to query a device's status at a fixed rate. For example,
    /// keyboard, mouse, and hub devices use this type of transfer to query
    /// their interrupt endpoints at a fixed rate.
    pub usb_async_interrupt_transfer: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        device_endpoint: u8,
        is_new_transfer: efi::Boolean,
        polling_interval: usize,
        data_length: usize,
        callback: Option<EfiAsyncUsbTransferCallback>,
        context: *mut c_void,
    ) -> efi::Status,
    /// Manages a USB device with a synchronous interrupt transfer pipe. Unlike
    /// `usb_async_interrupt_transfer`, this executes only once. Once it returns,
    /// regardless of status, the interrupt request is deleted.
    pub usb_sync_interrupt_transfer: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        device_endpoint: u8,
        data: *mut c_void,
        data_length: *mut usize,
        timeout: usize,
        status: *mut u32,
    ) -> efi::Status,
    /// Manages a USB device with an isochronous transfer pipe. Isochronous
    /// transfers are typically used to transfer streaming data.
    pub usb_isochronous_transfer: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        device_endpoint: u8,
        data: *mut c_void,
        data_length: usize,
        status: *mut u32,
    ) -> efi::Status,
    /// Manages a USB device with an asynchronous isochronous transfer pipe.
    /// A nonblocking USB isochronous transfer.
    pub usb_async_isochronous_transfer: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        device_endpoint: u8,
        data: *mut c_void,
        data_length: usize,
        isochronous_callback: EfiAsyncUsbTransferCallback,
        context: *mut c_void,
    ) -> efi::Status,
    /// Retrieves the USB Device Descriptor.
    pub usb_get_device_descriptor: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        device_descriptor: *mut EfiUsbDeviceDescriptor,
    ) -> efi::Status,
    /// Retrieves the USB Device Configuration Descriptor.
    pub usb_get_config_descriptor: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        config_descriptor: *mut EfiUsbConfigDescriptor,
    ) -> efi::Status,
    /// Retrieves the Interface Descriptor for a USB Device Controller.
    pub usb_get_interface_descriptor: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        interface_descriptor: *mut EfiUsbInterfaceDescriptor,
    ) -> efi::Status,
    /// Retrieves an Endpoint Descriptor within a USB Controller.
    pub usb_get_endpoint_descriptor: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        endpoint_index: u8,
        endpoint_descriptor: *mut EfiUsbEndpointDescriptor,
    ) -> efi::Status,
    /// Retrieves a Unicode string stored in a USB Device.
    pub usb_get_string_descriptor: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        lang_id: u16,
        string_id: u8,
        string: *mut *mut u16,
    ) -> efi::Status,
    /// Retrieves all the language ID codes that the USB device supports.
    pub usb_get_supported_languages: unsafe extern "efiapi" fn(
        this: *const EfiUsbIoProtocol,
        lang_id_table: *mut *mut u16,
        table_size: *mut u16,
    ) -> efi::Status,

    /// Resets and reconfigures the USB controller.
    pub usb_port_reset: unsafe extern "efiapi" fn(this: *const EfiUsbIoProtocol) -> efi::Status,
}

// SAFETY: EfiUsbIoProtocol is a C-compatible struct whose layout matches the USB IO GUID interface.
unsafe impl crate::uefi_protocol::ProtocolInterface for EfiUsbIoProtocol {
    const PROTOCOL_GUID: crate::BinaryGuid = USB_IO_PROTOCOL_GUID;
}
