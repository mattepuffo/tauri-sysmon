export interface PacketModel {
    no: number,
    time: string,
    ip_source: string,
    ip_destination: string,
    // ip_source: IpAddr,
    // ip_destination: IpAddr,
    source_port?: number,
    destination_port?: number,
    protocol: String,
    bytes: number,
    domain?: string,
    pid?: number,
    process?: string,
}

export interface SniffingProps {
    packets?: PacketModel[];
    is_elevated: boolean;
    onPause: (paused: boolean) => void;
}