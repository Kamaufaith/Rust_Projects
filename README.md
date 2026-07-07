# Rust Formatting and Traits

## Cargo Shipping Tracker
This exercise tests Rust Formatting and Traits skills by creating a struct called Cargo that tracks a shipping container. 
## Features
The following are the features for the exercise:
### Struct: 
Cargo
### Fields
- id: u32
- weight: f64
- destination: String
### Formatting Traits
- Debug: Derived automatically using [derive(Debug)] for developers to see raw data for debugging purposes.
- Display: Manually implemented to print a formatted string matching "Cargo #0042 [TO: TOKYO] -1250.50 kg"

### Formatting Constraints for Display
- id is be padded with leading zeros to a width of four characters.
- weight is displayed with exactly 2 dp.
- destination is converted to uppercase before the printout
