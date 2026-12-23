import type { SidebarsConfig } from "@docusaurus/plugin-content-docs";

// The reading order of a client implementer: connect, handshake, then terminal data.
const sidebars: SidebarsConfig = {
  spec: [
    "index",
    "conventions",
    {
      type: "category",
      label: "Connection",
      collapsed: false,
      items: ["transport", "handshake", "frames"],
    },
    {
      type: "category",
      label: "Daemon modules",
      collapsed: false,
      items: ["session", "job", "agent", "fs", "git", "plane", "settings"],
    },
  ],
};

export default sidebars;
