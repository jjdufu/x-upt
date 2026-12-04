import { createApp } from "vue";

import App from "./App.vue";
import { initActivityMonitor } from "./composables/activity";
import { router } from "./router";
import "./style.css";

initActivityMonitor();
createApp(App).use(router).mount("#app");
