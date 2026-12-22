import type * as Preset from "@docusaurus/preset-classic";
import type { Config } from "@docusaurus/types";
import { themes } from "prism-react-renderer";

const repo = "https://github.com/bp-bitplane/bitplane-protocol";

const config: Config = {
  title: "bitplane protocol",
  tagline: "The wire between bitplane clients, gateways and daemons",
  favicon: "img/favicon.svg",
  url: "https://protocol.bitplane.cloud",
  baseUrl: "/",
  onBrokenLinks: "throw",
  onBrokenAnchors: "throw",
  markdown: {
    format: "detect",
    mermaid: true,
    hooks: { onBrokenMarkdownLinks: "throw" },
  },
  themes: [
    "@docusaurus/theme-mermaid",
    [
      "@easyops-cn/docusaurus-search-local",
      {
        hashed: true,
        indexBlog: false,
        docsDir: ["../docs", "generated/reference"],
        docsRouteBasePath: ["/", "/reference"],
      },
    ],
  ],
  presets: [
    [
      "classic",
      {
        docs: {
          path: "../docs",
          routeBasePath: "/",
          sidebarPath: "./sidebars.ts",
          exclude: ["agents/**", "stack/**"],
          numberPrefixParser: false,
          editUrl: ({ docPath }) => `${repo}/edit/main/docs/${docPath}`,
        },
        blog: false,
        theme: { customCss: "./src/css/custom.css" },
      } satisfies Preset.Options,
    ],
  ],
  plugins: [
    [
      "@docusaurus/plugin-content-docs",
      { id: "reference", path: "generated/reference", routeBasePath: "reference" },
    ],
  ],
  themeConfig: {
    navbar: {
      title: "bitplane protocol",
      items: [
        { type: "docSidebar", sidebarId: "spec", label: "Spec", position: "left" },
        { to: "/reference", label: "Reference", position: "left", activeBaseRegex: "^/reference" },
        { href: repo, label: "GitHub", position: "right" },
      ],
    },
    docs: { sidebar: { hideable: true } },
    prism: {
      theme: themes.github,
      darkTheme: themes.dracula,
      additionalLanguages: ["rust", "toml"],
    },
  } satisfies Preset.ThemeConfig,
};

export default config;
