<p align="center">
  <a href="https://codemod.com">
      <picture>
          <source media="(prefers-color-scheme: dark)" srcset="/docs/images/intro/codemod-docs-hero-dark.jpg">
          <source media="(prefers-color-scheme: light)" srcset="/docs/images/intro/codemod-docs-hero-light.jpg">
          <img alt="Codemod Registry Header" src="/docs/images/intro/codemod-docs-hero-light.jpg"></picture>
  </a>

  <p align="center">
    <br />
    <a href="https://go.codemod.com/app">Platform</a>
    ·
    <a href="https://codemod.com/community">Community</a>
    ·
    <a href="https://docs.codemod.com">Docs</a>
  </p>
</p>

# Codemod

[![Community](https://img.shields.io/badge/slack-join-e9a820)](https://codemod.com/community)
[![License](https://img.shields.io/github/license/codemod/codemod)](LICENSE)

Codemod is the AI-powered, community-led platform for automating code migrations, framework upgrades, and large-scale changes.

This repo houses the **Codemod CLI** and its underlying **workflow engine** – everything you need to scaffold, test, and run codemods locally or in CI. The CLI can also connect to Codemod’s hosted Registry and Platform when you want to publish or orchestrate migrations across many repositories.

## Key Features

- [**Codemod CLI**](https://docs.codemod.com/community/cli) – Run, test, and publish codemods from your terminal or CI.
- [**Workflows**](https://docs.codemod.com/community/workflows) – Orchestrate multi-step migrations in TypeScript, with resumable steps and manual approval gates.
- [**JSSG**](https://docs.codemod.com/community/jssg) – JavaScript ast-grep: write powerful AST transformations in TypeScript with pattern matching and semantic analysis.
- [**Codemod Registry**](https://go.codemod.com/registry) – Share or discover community codemods via `npx codemod@next publish` or `npx codemod@next search`.
- [**Codemod MCP**](https://docs.codemod.com/community/model-context-protocol) – AI tools for code analysis, AST manipulation, and codemod creation in AI-powered IDEs.

## Getting Started

Codemod 2.0 is published on npm under the `next` tag, and `latest` is still 1.x, so these commands run `codemod@next`.

```bash
# 1) Open the interactive launcher
npx codemod@next

# 2) Scaffold a new codemod project
npx codemod@next init my-codemod

# 3) Run it locally
npx codemod@next workflow run -w my-codemod -t ./path/to/project

# 4) Publish it when you're ready
npx codemod@next publish my-codemod

# 5) Run it from the Registry
npx codemod@next @codemod/my-codemod
```

In an interactive terminal, bare `npx codemod@next` opens a launcher for creating a package or running one from the registry. In non-interactive contexts, it prints next steps and exits with status `1`.

See the full [CLI reference](https://docs.codemod.com/community/cli/reference) for every command and option.

## Codemod Platform

The CLI is the engine that powers campaigns inside [Codemod Platform](https://app.codemod.com).
Need to coordinate changes across multiple repositories, track progress, or collaborate with your team? The Platform adds insights, orchestration, dashboards, and authoring tools that help teams successfully land large-scale code migrations.

Explore our [documentation](https://docs.codemod.com) to learn more, and join the conversation or share your feedback in our [Slack community](https://go.codemod.com/community).

## Contributing

There are two ways to contribute to the Codemod ecosystem:

### Contribute to Codemod OSS

Help improve the CLI, workflow engine, and JSSG runtime. See the [contributing guide](/CONTRIBUTING.md) to get started with development setup, testing, and pull requests. Maintainers publish the CLI with the procedure in [RELEASING.md](/RELEASING.md).

### Build and share codemods

Create codemods for framework upgrades, security patches, or common refactoring patterns. Published codemods help the entire community migrate faster.

- [**Workflows quickstart**](https://docs.codemod.com/community/workflows) – Scaffold your first codemod package
- [**JSSG guide**](https://docs.codemod.com/community/jssg) – Write AST transformations in JS/TS
- [**Publishing**](https://docs.codemod.com/community/publishing) – Share your contributions to Codemod Registry

Looking for ideas? Spark a discussion in our [Slack community](https://go.codemod.com/community) or browse [Codemod Registry](https://go.codemod.com/registry) for codemods that could use improvements.

### Contributors ✨

![Chart of Codemod repo contributions](https://repobeats.axiom.co/api/embed/520c1e566aa9c25858d654a72a33c48c31783971.svg "Repobeats analytics image")

Thanks goes to these wonderful people ([emoji key](https://allcontributors.org/docs/en/emoji-key)):

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- prettier-ignore-start -->
<!-- markdownlint-disable -->
<table>
  <tbody>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/alexbit-codemod/"><img src="https://avatars.githubusercontent.com/u/78109534?v=4?s=100" width="100px;" alt="Alex Bit"/><br /><sub><b>Alex Bit</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=alexbit-codemod" title="Code">💻</a> <a href="https://github.com/codemod/codemod/commits?author=alexbit-codemod" title="Documentation">📖</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/mohebifar"><img src="https://avatars.githubusercontent.com/u/6104558?v=4?s=100" width="100px;" alt="Mohamad Mohebifar"/><br /><sub><b>Mohamad Mohebifar</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=mohebifar" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Amohebifar" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/devagrawal09"><img src="https://avatars.githubusercontent.com/u/19648701?v=4?s=100" width="100px;" alt="Dev Agrawal"/><br /><sub><b>Dev Agrawal</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=devagrawal09" title="Code">💻</a> <a href="https://github.com/codemod/codemod/commits?author=devagrawal09" title="Documentation">📖</a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://brunocroh.com"><img src="https://avatars.githubusercontent.com/u/13812512?v=4?s=100" width="100px;" alt="Bruno Rodrigues"/><br /><sub><b>Bruno Rodrigues</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=brunocroh" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/mohab-sameh"><img src="https://avatars.githubusercontent.com/u/37941642?v=4?s=100" width="100px;" alt="Mohab Sameh"/><br /><sub><b>Mohab Sameh</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=mohab-sameh" title="Code">💻</a> <a href="https://github.com/codemod/codemod/commits?author=mohab-sameh" title="Documentation">📖</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/Mohil-Ahuja"><img src="https://avatars.githubusercontent.com/u/73355489?v=4?s=100" width="100px;" alt="Mohil Ahuja"/><br /><sub><b>Mohil Ahuja</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=Mohil-Ahuja" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/sahilmob"><img src="https://avatars.githubusercontent.com/u/33333226?v=4?s=100" width="100px;" alt="Sahil H. Mobaidin"/><br /><sub><b>Sahil H. Mobaidin</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=sahilmob" title="Code">💻</a> <a href="https://github.com/codemod/codemod/commits?author=sahilmob" title="Documentation">📖</a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/siamak"><img src="https://avatars.githubusercontent.com/u/3109082?v=4?s=100" width="100px;" alt="Siamak"/><br /><sub><b>Siamak</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=siamak" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Asiamak" title="Bug reports">🐛</a> <a href="#design-siamak" title="Design">🎨</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/vangata-ve"><img src="https://avatars.githubusercontent.com/u/49841974?v=4?s=100" width="100px;" alt="Ivan Georgiev"/><br /><sub><b>Ivan Georgiev</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=vangata-ve" title="Code">💻</a> <a href="https://github.com/codemod/codemod/commits?author=vangata-ve" title="Documentation">📖</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://www.preetham.top/"><img src="https://avatars.githubusercontent.com/u/75422607?v=4?s=100" width="100px;" alt="Preetham Pemmasani"/><br /><sub><b>Preetham Pemmasani</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=ppmpreetham" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/kaezrr"><img src="https://avatars.githubusercontent.com/u/107052359?v=4?s=100" width="100px;" alt="Anjishnu Banerjee"/><br /><sub><b>Anjishnu Banerjee</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=kaezrr" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/amirabbas-gh"><img src="https://avatars.githubusercontent.com/u/93479436?v=4?s=100" width="100px;" alt="Amirabbas Ghasemi"/><br /><sub><b>Amirabbas Ghasemi</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=amirabbas-gh" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Aamirabbas-gh" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/AmirSa12"><img src="https://avatars.githubusercontent.com/u/63424665?v=4?s=100" width="100px;" alt="AmirHossein Sakhravi"/><br /><sub><b>AmirHossein Sakhravi</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=AmirSa12" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/camc314"><img src="https://avatars.githubusercontent.com/u/18101008?v=4?s=100" width="100px;" alt="Cameron"/><br /><sub><b>Cameron</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=camc314" title="Documentation">📖</a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://0xlakshan.github.io/"><img src="https://avatars.githubusercontent.com/u/39025880?v=4?s=100" width="100px;" alt="Lakshan Perera"/><br /><sub><b>Lakshan Perera</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=0xlakshan" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://augustinmauroy.github.io/"><img src="https://avatars.githubusercontent.com/u/97875033?v=4?s=100" width="100px;" alt="Augustin Mauroy"/><br /><sub><b>Augustin Mauroy</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=AugustinMauroy" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3AAugustinMauroy" title="Bug reports">🐛</a> <a href="#ideas-AugustinMauroy" title="Ideas, Planning, & Feedback">🤔</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://blog.xmatthias.com"><img src="https://avatars.githubusercontent.com/u/5024695?v=4?s=100" width="100px;" alt="Matthias"/><br /><sub><b>Matthias</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3Axmatthias" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/sid-maddy"><img src="https://avatars.githubusercontent.com/u/10049286?v=4?s=100" width="100px;" alt="Siddhesh Mhadnak"/><br /><sub><b>Siddhesh Mhadnak</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=sid-maddy" title="Documentation">📖</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/JakobJingleheimer"><img src="https://avatars.githubusercontent.com/u/3012099?v=4?s=100" width="100px;" alt="Jacob Smith"/><br /><sub><b>Jacob Smith</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=JakobJingleheimer" title="Documentation">📖</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/spirulence"><img src="https://avatars.githubusercontent.com/u/1297151?v=4?s=100" width="100px;" alt="Cameron Seebach"/><br /><sub><b>Cameron Seebach</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3Aspirulence" title="Bug reports">🐛</a> <a href="https://github.com/codemod/codemod/commits?author=spirulence" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/arybitskiy"><img src="https://avatars.githubusercontent.com/u/4195805?v=4?s=100" width="100px;" alt="Aleksy"/><br /><sub><b>Aleksy</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=arybitskiy" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Aarybitskiy" title="Bug reports">🐛</a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/poswalsameer"><img src="https://avatars.githubusercontent.com/u/106386145?v=4?s=100" width="100px;" alt="Sameer Poswal"/><br /><sub><b>Sameer Poswal</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=poswalsameer" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Aposwalsameer" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/nokturnal3301"><img src="https://avatars.githubusercontent.com/u/12803556?v=4?s=100" width="100px;" alt="Michael"/><br /><sub><b>Michael</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=nokturnal3301" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/stramel"><img src="https://avatars.githubusercontent.com/u/855184?v=4?s=100" width="100px;" alt="Michael Stramel"/><br /><sub><b>Michael Stramel</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=stramel" title="Documentation">📖</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/rzssh"><img src="https://avatars.githubusercontent.com/u/44036750?v=4?s=100" width="100px;" alt="Sasha"/><br /><sub><b>Sasha</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=rzssh" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Arzssh" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/Yugal41735"><img src="https://avatars.githubusercontent.com/u/74638775?v=4?s=100" width="100px;" alt="Yugal Agarwal"/><br /><sub><b>Yugal Agarwal</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=Yugal41735" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/AkshitGarg24"><img src="https://avatars.githubusercontent.com/u/153659573?v=4?s=100" width="100px;" alt="Akshit Garg"/><br /><sub><b>Akshit Garg</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=AkshitGarg24" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/manishjha-04"><img src="https://avatars.githubusercontent.com/u/128405481?v=4?s=100" width="100px;" alt="Manish Jha"/><br /><sub><b>Manish Jha</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3Amanishjha-04" title="Bug reports">🐛</a> <a href="https://github.com/codemod/codemod/commits?author=manishjha-04" title="Code">💻</a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/akash-kumar-dev"><img src="https://avatars.githubusercontent.com/u/154402631?v=4?s=100" width="100px;" alt="Akash Kumar"/><br /><sub><b>Akash Kumar</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=akash-kumar-dev" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://pardisp.github.io"><img src="https://avatars.githubusercontent.com/u/8430554?v=4?s=100" width="100px;" alt="Pardis Pashakhanloo"/><br /><sub><b>Pardis Pashakhanloo</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=ppashakhanloo" title="Code">💻</a> <a href="#blog-ppashakhanloo" title="Blogposts">📝</a> <a href="#data-ppashakhanloo" title="Data">🔣</a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://minimalistweb.dev"><img src="https://avatars.githubusercontent.com/u/37929992?v=4?s=100" width="100px;" alt="Mohammad Bagher Abiyat"/><br /><sub><b>Mohammad Bagher Abiyat</b></sub></a><br /><a href="#infra-Aslemammad" title="Infrastructure (Hosting, Build-Tools, etc)">🚇</a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://coderaiser.github.io"><img src="https://avatars.githubusercontent.com/u/1573141?v=4?s=100" width="100px;" alt="coderaiser"/><br /><sub><b>coderaiser</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=coderaiser" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://with-heart.xyz/"><img src="https://avatars.githubusercontent.com/u/1954752?v=4?s=100" width="100px;" alt="with-heart"/><br /><sub><b>with-heart</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3Awith-heart" title="Bug reports">🐛</a> <a href="https://github.com/codemod/codemod/commits?author=with-heart" title="Documentation">📖</a> <a href="#ideas-with-heart" title="Ideas, Planning, & Feedback">🤔</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/henryqdineen"><img src="https://avatars.githubusercontent.com/u/682132?v=4?s=100" width="100px;" alt="Henry Q. Dineen"/><br /><sub><b>Henry Q. Dineen</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=henryqdineen" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Ahenryqdineen" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/dmytro068"><img src="https://avatars.githubusercontent.com/u/125881252?v=4?s=100" width="100px;" alt="Dmytro Hryshyn"/><br /><sub><b>Dmytro Hryshyn</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=dmytro068" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Admytro068" title="Bug reports">🐛</a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/grzim"><img src="https://avatars.githubusercontent.com/u/8398557?v=4?s=100" width="100px;" alt="Grzegorz"/><br /><sub><b>Grzegorz</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3Agrzim" title="Bug reports">🐛</a> <a href="https://github.com/codemod/codemod/commits?author=grzim" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://zachwolf.com"><img src="https://avatars.githubusercontent.com/u/606237?v=4?s=100" width="100px;" alt="Zach Wolf"/><br /><sub><b>Zach Wolf</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3Azachwolf" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/hbjORbj"><img src="https://avatars.githubusercontent.com/u/32841130?v=4?s=100" width="100px;" alt="Benny Joo"/><br /><sub><b>Benny Joo</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=hbjORbj" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3AhbjORbj" title="Bug reports">🐛</a> <a href="https://github.com/codemod/codemod/commits?author=hbjORbj" title="Documentation">📖</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/35C4n0r"><img src="https://avatars.githubusercontent.com/u/70096901?v=4?s=100" width="100px;" alt="Jay Kumar"/><br /><sub><b>Jay Kumar</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=35C4n0r" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/ml"><img src="https://avatars.githubusercontent.com/u/1509?v=4?s=100" width="100px;" alt="Maciej Lotkowski"/><br /><sub><b>Maciej Lotkowski</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3Aml" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/arshcodemod"><img src="https://avatars.githubusercontent.com/u/167029627?v=4?s=100" width="100px;" alt="arshcodemod"/><br /><sub><b>arshcodemod</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=arshcodemod" title="Documentation">📖</a> <a href="#talk-arshcodemod" title="Talks">📢</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://fujino.dev"><img src="https://avatars.githubusercontent.com/u/7889778?v=4?s=100" width="100px;" alt="Shinya Fujino"/><br /><sub><b>Shinya Fujino</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=morinokami" title="Documentation">📖</a> <a href="https://github.com/codemod/codemod/commits?author=morinokami" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Amorinokami" title="Bug reports">🐛</a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://getstell.com"><img src="https://avatars.githubusercontent.com/u/106824?v=4?s=100" width="100px;" alt="Espen Bye"/><br /><sub><b>Espen Bye</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3Aespenbye" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://jakeriordan.dev"><img src="https://avatars.githubusercontent.com/u/38506433?v=4?s=100" width="100px;" alt="Jake Riordan"/><br /><sub><b>Jake Riordan</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=Hazetheai" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3AHazetheai" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/Baghdasarov"><img src="https://avatars.githubusercontent.com/u/16937233?v=4?s=100" width="100px;" alt="Norayr Baghdasarov"/><br /><sub><b>Norayr Baghdasarov</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=Baghdasarov" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3ABaghdasarov" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/Nuurek"><img src="https://avatars.githubusercontent.com/u/12049357?v=4?s=100" width="100px;" alt="Nuurek"/><br /><sub><b>Nuurek</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=Nuurek" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3ANuurek" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://farzadyz.me/"><img src="https://avatars.githubusercontent.com/u/8332043?v=4?s=100" width="100px;" alt="Farzad Yousefzadeh"/><br /><sub><b>Farzad Yousefzadeh</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=farskid" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://www.linkedin.com/in/harshgupta749"><img src="https://avatars.githubusercontent.com/u/22460730?v=4?s=100" width="100px;" alt="Harsh Gupta"/><br /><sub><b>Harsh Gupta</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=Harsh24893" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://medium.com/@greg-pabian/"><img src="https://avatars.githubusercontent.com/u/35925521?v=4?s=100" width="100px;" alt="Greg Pabian"/><br /><sub><b>Greg Pabian</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=grzpab" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Agrzpab" title="Bug reports">🐛</a> <a href="https://github.com/codemod/codemod/commits?author=grzpab" title="Documentation">📖</a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://maxleiter.com/"><img src="https://avatars.githubusercontent.com/u/8675906?v=4?s=100" width="100px;" alt="Max Leiter"/><br /><sub><b>Max Leiter</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=MaxLeiter" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://zergus.github.io/"><img src="https://avatars.githubusercontent.com/u/5468045?v=4?s=100" width="100px;" alt="Serhii Melnyk"/><br /><sub><b>Serhii Melnyk</b></sub></a><br /><a href="#ideas-Zergus" title="Ideas, Planning, & Feedback">🤔</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/kevtran2"><img src="https://avatars.githubusercontent.com/u/44513934?v=4?s=100" width="100px;" alt="kevtran2"/><br /><sub><b>kevtran2</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=kevtran2" title="Documentation">📖</a> <a href="https://github.com/codemod/codemod/commits?author=kevtran2" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://georgewl.dev"><img src="https://avatars.githubusercontent.com/u/5931248?v=4?s=100" width="100px;" alt="George W Langham"/><br /><sub><b>George W Langham</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3AGeorgeWL" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/AnielloFalcone"><img src="https://avatars.githubusercontent.com/u/16816912?v=4?s=100" width="100px;" alt="Aniello Falcone"/><br /><sub><b>Aniello Falcone</b></sub></a><br /><a href="https://github.com/codemod/codemod/issues?q=author%3AAnielloFalcone" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://jonathangiardino.com"><img src="https://avatars.githubusercontent.com/u/47124762?v=4?s=100" width="100px;" alt="Jonathan Giardino"/><br /><sub><b>Jonathan Giardino</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=jonathangiardino" title="Code">💻</a> <a href="https://github.com/codemod/codemod/issues?q=author%3Ajonathangiardino" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/diboune"><img src="https://avatars.githubusercontent.com/u/60890389?v=4?s=100" width="100px;" alt="Mohamed Amine Diboune"/><br /><sub><b>Mohamed Amine Diboune</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=diboune" title="Code">💻</a></td>
    </tr>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/siffogh"><img src="https://avatars.githubusercontent.com/u/4761023?v=4?s=100" width="100px;" alt="Seif Ghezala"/><br /><sub><b>Seif Ghezala</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=siffogh" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://www.toptal.com/resume/ahmad-soliman"><img src="https://avatars.githubusercontent.com/u/3511001?v=4?s=100" width="100px;" alt="Ahmad Soliman"/><br /><sub><b>Ahmad Soliman</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=ahmadsoliman" title="Code">💻</a></td>
      <td align="center" valign="top" width="14.28%"><a href="http://jahred.me"><img src="https://avatars.githubusercontent.com/u/13903378?v=4?s=100" width="100px;" alt="Jahred Hope"/><br /><sub><b>Jahred Hope</b></sub></a><br /><a href="https://github.com/codemod/codemod/commits?author=jahredhope" title="Code">💻</a></td>
    </tr>
  </tbody>
</table>

<!-- markdownlint-restore -->
<!-- prettier-ignore-end -->

<!-- ALL-CONTRIBUTORS-LIST:END -->

This project follows the [all-contributors](https://github.com/all-contributors/all-contributors) specification. Contributions of any kind welcome!
