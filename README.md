# rc_plane

Rust workspace crates for an RC plane project built for the MURSO festival. Feel free to use or adapt anything here for your own build.

## Workspace Crates

Current status—some parts are still in progress or planned:

- **`controller` (Active):** Runs on a PC, translates controller inputs into aircraft commands, and sends them over `serialport`.
- **`indicators` (Active):** Helper crate for driving LED indicators on the plane controller PCB.
- **`plane_controller` (Planned):** Aircraft control layer that delegates logic to helper crates to keep testing straightforward.

## Platform Support

Targeted at **Linux** and **ESP-WROOM-32**. Other platforms should be straightforward given the modular layout, though I won't be maintaining them—forks are welcome.

## Contributing

PRs will likely be rejected unless they're genuinely useful, in which case I'll take a look. Open one if you think it's worth it.

## License

GPL-3.0
