#![no_std]

use xpanse_api::{
    bus::allocator::BusAllocator,
    driver::{Driver, DriverError, DriverMeta},
    gpio_bank::{BankPins, GpioBank},
    interfaces::buttons::{pin_button, A, B, X},
    interfaces::encoder::pin_rotary_encoder,
    metadata::{ModuleDetectResistor, ModuleID, ModuleSlot},
    registry::Registry,
};

// my driver struct for the rotary encoder module
// keeping this zero-sized since xpanse handles memory overhead
pub struct EncoderTwoButtonDriver;

// setting my module id so the firmware knows its mine
// matching these with my physical md0 and md1 resistor setup on the board
impl DriverMeta for EncoderTwoButtonDriver {
    const ID: ModuleID = ModuleID {
        md0: ModuleDetectResistor::R1K, // i need to swap this if i change my md0 resistor
        md1: ModuleDetectResistor::R1K, // i need to swap this if i change my md1 resistor
    };
}

// registering all my module hardware inputs into the system registry
impl<G: BankPins> Driver<G> for EncoderTwoButtonDriver {
    async fn create(
        gpio_bank: GpioBank<G>,
        slot: ModuleSlot,
        registry: &mut Registry,
        bus_allocator: &mut BusAllocator,
    ) -> Result<(), DriverError> {
        // im not using i2c or spi for this module so ignoring the bus allocator
        let _ = bus_allocator;

        // mapping my first extra button to gpio2 and setting it as button a
        registry.register(
            slot,
            EncoderTwoButtonDriver::ID,
            pin_button::<A>(gpio_bank.gpio2.into()),
        );

        // mapping my second extra button to gpio3 and setting it as button b
        registry.register(
            slot,
            EncoderTwoButtonDriver::ID,
            pin_button::<B>(gpio_bank.gpio3.into()),
        );

        // mapping the push switch inside my encoder shaft to gpio4 as button x
        registry.register(
            slot,
            EncoderTwoButtonDriver::ID,
            pin_button::<X>(gpio_bank.gpio4.into()),
        );

        // hooking up my encoder pins (gpio0 for phase a, gpio1 for phase b)
        registry.register(
            slot,
            EncoderTwoButtonDriver::ID,
            pin_rotary_encoder(
                gpio_bank.gpio0.into(),
                gpio_bank.gpio1.into(),
            ),
        );

        // returning ok to signal setup finished properly
        Ok(())
    }
}
