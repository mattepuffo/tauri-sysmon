export interface BatteryState {
    index: number,
    state: string,
    charge_percent: number,
    time_to_full: string,
    time_to_empty: string,
    cycle_count?: number,
    energy_full_design_wh: number,
    energy_full_wh: number,
}