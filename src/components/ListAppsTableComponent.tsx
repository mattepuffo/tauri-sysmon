import {PropsListApps} from "../models/PropsListApps.ts";
import {For} from "solid-js";

export default function ListAppsTableComponent(props: PropsListApps) {
    return (
        <div>
            <div class="table-responsive" style={{height: "80vh", "overflow-y": "auto"}}>

                <table class="table table-striped table-bordered table-hover table-sm align-middle">
                    <thead class="sticky-top table-dark">
                        <tr>
                            <th>Name</th>
                            <th>Publisher</th>
                            <th>Version</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For each={props.list}>
                            {(it) => (
                                <tr>
                                    <td>
                                        {
                                            // @ts-ignore
                                            it.name
                                        }
                                    </td>

                                    <td>
                                        {
                                            // @ts-ignore
                                            it.publisher
                                        }
                                    </td>

                                    <td>
                                        {
                                            // @ts-ignore
                                            it.version
                                        }
                                    </td>
                                </tr>
                            )}
                        </For>
                    </tbody>
                </table>

            </div>
        </div>
    );
}