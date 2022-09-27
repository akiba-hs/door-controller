#[repr(u8)]
pub enum InterruptVector {
    Default = 0,
    ExternalInterruptRequest0 = 1,
    ExternalInterruptRequest1 = 2,
    PinChangeInterruptRequest0 = 3,
    PinChangeInterruptRequest1 = 4,
    PinChangeInterruptRequest2 = 5,
    WatchdogTimeOutInterrupt = 6,
    TimerCounter2CompareMatchA = 7,
    TimerCounter2CompareMatchB = 8,
    TimerCounter2Overflow = 9,
    TimerCounter1CaptureEvent = 10,
    TimerCounter1CompareMatchA = 11,
    TimerCounter1CompareMatchB = 12,
    TimerCounter1Overflow = 13,
    TimerCounter0CompareMatchA = 14,
    TimerCounter0CompareMatchB = 15,
    TimerCounter0Overflow = 16,
    SPISerialTransferComplete = 17,
    USARTRxComplete = 18,
    USARTDataRegisterEmpty = 19,
    USARTTxComplete = 20,
    ADCConversionComplete = 21,
    EEPROMReady = 22,
    AnalogComparator = 23,
    TwoWireSerialInterface = 24,
    StoreProgramMemoryRead = 25,
}

#[macro_export]
macro_rules! isr {
    (Default,                    $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_default() { $e } };
    (ExternalInterruptRequest0,  $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_1()  { $e } };
    (ExternalInterruptRequest1,  $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_2()  { $e } };
    (PinChangeInterruptRequest0, $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_3()  { $e } };
    (PinChangeInterruptRequest1, $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_4()  { $e } };
    (PinChangeInterruptRequest2, $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_5()  { $e } };
    (WatchdogTimeOutInterrupt,   $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_6()  { $e } };
    (TimerCounter2CompareMatchA, $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_7()  { $e } };
    (TimerCounter2CompareMatchB, $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_8()  { $e } };
    (TimerCounter2Overflow,      $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_9()  { $e } };
    (TimerCounter1CaptureEvent,  $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_10() { $e } };
    (TimerCounter1CompareMatchA, $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_11() { $e } };
    (TimerCounter1CompareMatchB, $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_12() { $e } };
    (TimerCounter1Overflow,      $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_13() { $e } };
    (TimerCounter0CompareMatchA, $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_14() { $e } };
    (TimerCounter0CompareMatchB, $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_15() { $e } };
    (TimerCounter0Overflow,      $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_16() { $e } };
    (SPISerialTransferComplete,  $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_17() { $e } };
    (USARTRxComplete,            $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_18() { $e } };
    (USARTDataRegisterEmpty,     $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_19() { $e } };
    (USARTTxComplete,            $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_20() { $e } };
    (ADCConversionComplete,      $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_21() { $e } };
    (EEPROMReady,                $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_22() { $e } };
    (AnalogComparator,           $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_23() { $e } };
    (TwoWireSerialInterface,     $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_24() { $e } };
    (StoreProgramMemoryRead,     $e:expr) => { #[no_mangle] pub unsafe extern "avr-interrupt" fn __vector_25() { $e } };
}