import {createSignal, onMount, onCleanup} from "solid-js";
import {invoke} from "@tauri-apps/api/core";
import ProcsTableComponent from "./components/ProcsTableComponent";
import {ProcessInfo} from "./models/ProcessInfo.ts";
import {Tab, Tabs} from "solid-bootstrap";
import OverviewComponent from "./components/OverviewComponent.tsx";
import {OverviewData} from "./models/OverviewData.ts";
import ListAppsTableComponent from "./components/ListAppsTableComponent.tsx";

export default function App() {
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

    let interval: number | undefined;

    onMount(() => {
        const fetchData = async () => {
            if (paused() && key() === "processi") return;

            const [procs, ov] = await Promise.all([
                invoke<ProcessInfo[]>("get_processes", {filter: filter()}),
                invoke<OverviewData>("get_overview"),
            ]);

            setProcesses(procs);
            setOverview(ov);
        };

        fetchData();

        interval = setInterval(fetchData, 2000);

        invoke<string[]>("get_installed_apps")
            .then(setListApps)
            .catch(err => console.error("Errore caricamento app:", err));
    });

    onCleanup(() => clearInterval(interval));

    return (
        <div class="container-fluid p-3">
            <div class="row g-3">
                <div class="col">

                    <h4 class="mb-3">
                        <i class="bi bi-cpu me-2"></i>Tauri Sysmon
                    </h4>

                    <Tabs id="controlled-tab-example"
                          activeKey={key()}
                          onSelect={(k) => setKey(k)}
                          variant="pills"
                          class="mb-3">

                        <Tab eventKey="overview" title="Panoramica">
                            <OverviewComponent overview={overview()}/>
                        </Tab>

                        <Tab eventKey="processi" title="Processi">
                            <ProcsTableComponent processes={processes()}
                                                 filter={filter()}
                                                 onFilterChange={setFilter}
                                                 onPause={setPaused}/>
                        </Tab>

                        <Tab eventKey="list_apps" title="App installate">
                            <ListAppsTableComponent list={listApps()}/>
                        </Tab>
                    </Tabs>

                </div>
            </div>
        </div>
    );
}