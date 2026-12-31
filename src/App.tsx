import {createSignal, onMount, onCleanup} from "solid-js";
import {invoke} from "@tauri-apps/api/core";
import ProcsTableComponent from "./components/ProcsTableComponent";
import {ProcessInfo} from "./models/ProcessInfo.ts";
import {Button, Container, ListGroup, Modal, Nav, Navbar, Tab, Tabs} from "solid-bootstrap";
import OverviewComponent from "./components/OverviewComponent.tsx";
import {OverviewData} from "./models/OverviewData.ts";
import ListAppsTableComponent from "./components/ListAppsTableComponent.tsx";
import {getVersion} from "@tauri-apps/api/app";
import SniffingComponent from "./components/SniffingComponent.tsx";
import {GpuModel} from "./models/GpuModel.ts";
import GpusTableComponent from "./components/GpusTableComponent.tsx";
import {PacketModel} from "./models/SniffingProps.ts";

export default function App() {
    const [appVersion, setAppVersion] = createSignal<string>("");
    const [paused, setPaused] = createSignal(false);
    const [key, setKey] = createSignal('overview');
    const [processes, setProcesses] = createSignal<ProcessInfo[]>([]);
    const [filter, setFilter] = createSignal("all");
    const [overview, setOverview] = createSignal<OverviewData>({
        cpu_usage: 0,
        net_rx_kbps: 0,
        net_tx_kbps: 0,
        ram_used_mb: 0,
        ram_total_mb: 0,
        swap_used_mb: 0,
        swap_total_mb: 0,
        disks: [],
        net_interfaces: [],
        wifi_ssid: '',
        battery_state: []
    });
    const [listApps, setListApps] = createSignal<string[]>([]);
    const [isElevated, setIsElevated] = createSignal<boolean>(false);
    const [pausedGpu, setPausedGpu] = createSignal(false);
    const [gpuList, setGpuList] = createSignal<GpuModel[]>([]);
    const [packetsInfo, setPacketsInfo] = createSignal<PacketModel[]>([]);
    const [pausedSniffer, setPausedSniffer] = createSignal(false);

    const [showModalInfo, setShowModalInfo] = createSignal(false);
    const handleOpenModalInfo = () => setShowModalInfo(true);
    const handleCloseModalInfo = () => setShowModalInfo(false);

    let interval: number | undefined;

    onMount(() => {
        const fetchData = async () => {
            if (paused() && key() === "processi") return;
            if (pausedSniffer() && key() === "sniffer_rete") return;
            if (pausedGpu() && key() === "gpus") return;

            const [procs, ov, gpus] = await Promise.all([
                invoke<ProcessInfo[]>("get_processes", {filter: filter()}),
                invoke<OverviewData>("get_overview"),
                invoke<GpuModel[]>("get_gpu_usage"),
            ]);

            if (isElevated()) {
                const [packets] = await Promise.all([
                    invoke<PacketModel[]>("sniffer"),
                ]);

                setPacketsInfo(packets);
            }

            setProcesses(procs);
            setOverview(ov);
            setGpuList(gpus);
        };

        fetchData();

        interval = setInterval(fetchData, 2000);

        invoke<string[]>("get_installed_apps")
            .then(setListApps)
            .catch(err => console.error("Errore caricamento app:", err));

        printVersion();
        checkPrivilege();
    });

    onCleanup(() => clearInterval(interval));

    const printVersion = async () => {
        const version = await getVersion();
        setAppVersion(version);
    }

    const checkPrivilege = async () => {
        const res = await invoke<boolean>("get_is_elevated");
        setIsElevated(res);
    }

    return (
        <>
            <Navbar bg="dark" sticky="top" variant="dark">
                <Container fluid>
                    <Navbar.Brand href="#" class="text-white">
                        <i class="bi bi-cpu me-2"></i> Tauri Sysmon
                    </Navbar.Brand>

                    <Navbar.Toggle aria-controls="navbarScroll"/>
                    <Nav class="me-auto">
                        <Nav.Link href="#" onClick={handleOpenModalInfo}>Versione</Nav.Link>
                    </Nav>
                </Container>
            </Navbar>

            <div class="container-fluid p-3">
                <div class="row g-3">
                    <div class="col">

                        <Tabs id="controlled-tab-example"
                              activeKey={key()}
                              onSelect={(k) => setKey(k)}
                              class="mb-3">

                            <Tab eventKey="overview" title="Panoramica">
                                <OverviewComponent overview={overview()}/>
                            </Tab>

                            <Tab eventKey="processi" title="Processi">
                                <ProcsTableComponent processes={processes()}
                                                     filter={filter()}
                                                     onFilterChange={setFilter}
                                                     onPause={setPaused}
                                />
                            </Tab>

                            <Tab eventKey="gpus" title="GPU">
                                <GpusTableComponent list={gpuList()}
                                                    onPause={setPausedGpu}/>
                            </Tab>

                            <Tab eventKey="list_apps" title="App installate">
                                <ListAppsTableComponent list={listApps()}/>
                            </Tab>

                            <Tab eventKey="sniffing_rete" title="Sniffer di rete">
                                <SniffingComponent
                                    packets={packetsInfo()}
                                    is_elevated={isElevated()}
                                    onPause={setPausedSniffer}/>
                            </Tab>
                        </Tabs>

                    </div>
                </div>
            </div>

            {/*MODALI*/}
            <Modal size="lg"
                   show={showModalInfo()}
                   onHide={handleCloseModalInfo}>
                <Modal.Body>
                    <ListGroup>
                        <ListGroup.Item>Versione: {appVersion()}</ListGroup.Item>
                        <ListGroup.Item>Panoramica: grafici in tempo reale su utilizzo delle risorse</ListGroup.Item>
                        <ListGroup.Item>
                            Processi: lista dei processi attivi con refresh e colonne a scelta
                        </ListGroup.Item>
                        <ListGroup.Item>
                            App installate: lista delle applicazioni installate
                        </ListGroup.Item>
                    </ListGroup>
                </Modal.Body>

                <Modal.Footer>
                    <Button variant="secondary" onClick={handleCloseModalInfo}>Chiudi</Button>
                </Modal.Footer>
            </Modal>
        </>
    );
}