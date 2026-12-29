# Changelog

## [0.35.1](https://github.com/wasmerio/anybuild/compare/v0.35.0...v0.35.1) (2026-12-29)


### Bug Fixes

* contain source symlinks in local builds and Docker contexts ([#155](https://github.com/wasmerio/anybuild/issues/155)) ([7f5d67b](https://github.com/wasmerio/anybuild/commit/7f5d67b076513ccbbc7ae3eda67ece5c591a7896))

## [0.35.0](https://github.com/wasmerio/anybuild/compare/v0.34.1...v0.35.0) (2026-12-22)


### Features

* suggest a minimal bug report when a build fails ([#152](https://github.com/wasmerio/anybuild/issues/152)) ([6365e8f](https://github.com/wasmerio/anybuild/commit/6365e8f00d03f369a22990c81c347c66bf3dae1d))


### Bug Fixes

* pin mise to v2026.12.15 in Docker builds and runtime images ([#150](https://github.com/wasmerio/anybuild/issues/150)) ([fe88c8b](https://github.com/wasmerio/anybuild/commit/fe88c8b80f50e67d254cd0ae23bef270a8e87f17))

## [0.34.1](https://github.com/wasmerio/anybuild/compare/v0.34.0...v0.34.1) (2026-12-20)


### Bug Fixes

* install extended Hugo with the mise GitHub backend ([15cff6a](https://github.com/wasmerio/anybuild/commit/15cff6ac590fc00ae6c5335089ad6d65a1f8e8ac))
* install go-wasix with the mise GitHub backend ([cf8401b](https://github.com/wasmerio/anybuild/commit/cf8401bdf7e8c866e6510b7ccc75d1f52c5bfc54))
* install PHP with the mise GitHub backend ([54749d4](https://github.com/wasmerio/anybuild/commit/54749d4593a96789b4d5176ce32a4a516493b666))

## [0.34.0](https://github.com/wasmerio/anybuild/compare/v0.33.3...v0.34.0) (2026-11-20)


### Features

* pass Wasmer registry packages through as runtime dependencies ([#143](https://github.com/wasmerio/anybuild/issues/143)) ([67e0052](https://github.com/wasmerio/anybuild/commit/67e0052d79b9eb4f069895be730ce7837b551cfb))

## [0.33.3](https://github.com/wasmerio/anybuild/compare/v0.33.2...v0.33.3) (2026-11-10)


### Bug Fixes

* use dirent type in glob_at_depth to avoid stat per entry ([#139](https://github.com/wasmerio/anybuild/issues/139)) ([07ef2f7](https://github.com/wasmerio/anybuild/commit/07ef2f7a928ed15707c4ea3c1267b557670f6257))

## [0.33.2](https://github.com/wasmerio/anybuild/compare/v0.33.1...v0.33.2) (2026-10-30)


### Bug Fixes

* skip pruning when optimizing Node dependencies ([#137](https://github.com/wasmerio/anybuild/issues/137)) ([f0b462e](https://github.com/wasmerio/anybuild/commit/f0b462e787ce97992abe4985fef4a9603abbd9f0))

## [0.33.1](https://github.com/wasmerio/anybuild/compare/v0.33.0...v0.33.1) (2026-10-22)


### Bug Fixes

* default to phpix 0.3.1 ([#135](https://github.com/wasmerio/anybuild/issues/135)) ([a282dac](https://github.com/wasmerio/anybuild/commit/a282dac7cc2463de7ccb27eb998e796fd041e7a2))
* fail build instead of deploying 404 static app ([#134](https://github.com/wasmerio/anybuild/issues/134)) ([bc98107](https://github.com/wasmerio/anybuild/commit/bc98107605c7c1037b5f54f498b07233eabecb47))

## [0.33.0](https://github.com/wasmerio/anybuild/compare/v0.32.2...v0.33.0) (2026-10-05)


### Features

* add shared runtime dependencies and Sendmail support ([#132](https://github.com/wasmerio/anybuild/issues/132)) ([a893d10](https://github.com/wasmerio/anybuild/commit/a893d1005135bad82d90530f1b9402eebf43cca2))

## [0.32.2](https://github.com/wasmerio/anybuild/compare/v0.32.1...v0.32.2) (2026-10-03)


### Bug Fixes

* infer Node build commands from the resolved package manager ([#130](https://github.com/wasmerio/anybuild/issues/130)) ([b455ed7](https://github.com/wasmerio/anybuild/commit/b455ed765aadaa8d43323f30488969980ec1e263))

## [0.32.1](https://github.com/wasmerio/anybuild/compare/v0.32.0...v0.32.1) (2026-10-03)


### Bug Fixes

* preserve Python app module names ([#128](https://github.com/wasmerio/anybuild/issues/128)) ([5cc24bf](https://github.com/wasmerio/anybuild/commit/5cc24bfc40b80ee55b9a7c3de1515dc026687afe))

## [0.32.0](https://github.com/wasmerio/anybuild/compare/v0.31.0...v0.32.0) (2026-10-01)


### Features

* support Typecho with persistent Wasmer storage ([#126](https://github.com/wasmerio/anybuild/issues/126)) ([839939e](https://github.com/wasmerio/anybuild/commit/839939e63f11702ee21e736b7e6ed527ab4107de))

## [0.31.0](https://github.com/wasmerio/anybuild/compare/v0.30.0...v0.31.0) (2026-10-01)


### Features

* support external EdgeJS engine and test both runtimes ([#124](https://github.com/wasmerio/anybuild/issues/124)) ([fe6aca9](https://github.com/wasmerio/anybuild/commit/fe6aca9d91d4ea04675d8a1e158a1c600c5ecd79))


### Bug Fixes

* update phpix to 0.3.0 ([#123](https://github.com/wasmerio/anybuild/issues/123)) ([958463f](https://github.com/wasmerio/anybuild/commit/958463f1237ebec35d7eacb6f10a95de56f166b4))

## [0.30.0](https://github.com/wasmerio/anybuild/compare/v0.29.0...v0.30.0) (2026-09-30)


### Features

* open backend version update PRs after Anybuild releases ([#122](https://github.com/wasmerio/anybuild/issues/122)) ([ed4427a](https://github.com/wasmerio/anybuild/commit/ed4427a3b1e2a8a8774024d7acabd83cfb2a7305))


### Bug Fixes

* default Drupal to PHPix and export pnpm workspaces ([#121](https://github.com/wasmerio/anybuild/issues/121)) ([2729bb1](https://github.com/wasmerio/anybuild/commit/2729bb164e1bbf509b7fb5290e0f3cea0149d447))
* generate safe internal Docker image names ([#119](https://github.com/wasmerio/anybuild/issues/119)) ([7502b17](https://github.com/wasmerio/anybuild/commit/7502b17de404c0ae7866e6376d7dbcc17d07ddfe))

## [0.29.0](https://github.com/wasmerio/anybuild/compare/v0.28.5...v0.29.0) (2026-09-15)


### Features

* allow passing build env vars with --env ([#111](https://github.com/wasmerio/anybuild/issues/111)) ([93982ae](https://github.com/wasmerio/anybuild/commit/93982ae0f3ad3d91bc3bcfa1cdd30f24ea4812a2))


### Bug Fixes

* pin pnpm version if one is not explicitly specified ([#116](https://github.com/wasmerio/anybuild/issues/116)) ([a3bfbaf](https://github.com/wasmerio/anybuild/commit/a3bfbaf90d70d24448450b0b2aa5b1a63449c67d))

## [0.28.5](https://github.com/wasmerio/anybuild/compare/v0.28.4...v0.28.5) (2026-09-15)


### Bug Fixes

* **python:** improve WASIX packaging, MCP support, and source staging ([#115](https://github.com/wasmerio/anybuild/issues/115)) ([46b93f3](https://github.com/wasmerio/anybuild/commit/46b93f3e8d220a1c37aa2087ca51eca756cdc690))

## [0.28.4](https://github.com/wasmerio/anybuild/compare/v0.28.3...v0.28.4) (2026-09-08)


### Bug Fixes

* **wasmer:** pass application env via dotenv file ([#113](https://github.com/wasmerio/anybuild/issues/113)) ([7b08d7b](https://github.com/wasmerio/anybuild/commit/7b08d7b1696945ab5c60c2c0f118ee2b6c80690b))

## [0.28.3](https://github.com/wasmerio/anybuild/compare/v0.28.2...v0.28.3) (2026-09-01)


### Bug Fixes

* Respect gitignore in Node-static subdirectory builds ([#109](https://github.com/wasmerio/anybuild/issues/109)) ([699b6f6](https://github.com/wasmerio/anybuild/commit/699b6f6ba673c71b75e75e5ed72998ab02e0326f))

## [0.28.2](https://github.com/wasmerio/anybuild/compare/v0.28.1...v0.28.2) (2026-08-31)


### Bug Fixes

* **wasmer:** update edgejs-quickjs to 0.2.0 ([#107](https://github.com/wasmerio/anybuild/issues/107)) ([31c20da](https://github.com/wasmerio/anybuild/commit/31c20dad9cc8170899640d9fb0219efafed57cc0))

## [0.28.1](https://github.com/wasmerio/anybuild/compare/v0.28.0...v0.28.1) (2026-08-31)


### Bug Fixes

* Fix some templates when using subdirs ([#105](https://github.com/wasmerio/anybuild/issues/105)) ([780bb94](https://github.com/wasmerio/anybuild/commit/780bb94ce0e737a4e1b9a16af82d013b47cb098c))

## [0.28.0](https://github.com/wasmerio/anybuild/compare/v0.27.2...v0.28.0) (2026-08-21)


### Features

* Add support for multiple deployment platforms ([#98](https://github.com/wasmerio/anybuild/issues/98)) ([53871ae](https://github.com/wasmerio/anybuild/commit/53871ae2ad123343ba80df69a1b24647862a0e6e))

## [0.27.2](https://github.com/wasmerio/anybuild/compare/v0.27.1...v0.27.2) (2026-08-12)


### Bug Fixes

* trigger patch release ([2f151d3](https://github.com/wasmerio/anybuild/commit/2f151d39042531e9a0cba4848706eab5db87b6b0))

## [0.27.1](https://github.com/wasmerio/anybuild/compare/v0.27.0...v0.27.1) (2026-08-12)


### Bug Fixes

* update phpix to 0.3.0-rc.5 ([ea1a475](https://github.com/wasmerio/anybuild/commit/ea1a4756f95fbc3098952c9d650ac5a8ce624850))

## [0.27.0](https://github.com/wasmerio/anybuild/compare/v0.26.5...v0.27.0) (2026-08-11)


### Features

* allow passing wasix python registry ([#93](https://github.com/wasmerio/anybuild/issues/93)) ([54d68d6](https://github.com/wasmerio/anybuild/commit/54d68d619d918db48e869aee83db1ab96c17c31a))


### Bug Fixes

* restore language installation command ([#91](https://github.com/wasmerio/anybuild/issues/91)) ([c98324e](https://github.com/wasmerio/anybuild/commit/c98324e78ec052b76e7bdf8e2d7be34e7366063d))

## [0.26.5](https://github.com/wasmerio/anybuild/compare/v0.26.4...v0.26.5) (2026-08-05)


### Bug Fixes

* Update Edge.js to 0.1.3 ([a0bd0dd](https://github.com/wasmerio/anybuild/commit/a0bd0ddb9216359e9e9184d97f37a2457c298ba6))
* Update edgejs and phpix versions to latest ([1b2f29a](https://github.com/wasmerio/anybuild/commit/1b2f29af747e5b0eb02c5087b37af78e8ad255d6))
* update EdgeJS dependency to 0.1.1 ([#87](https://github.com/wasmerio/anybuild/issues/87)) ([6be5fd5](https://github.com/wasmerio/anybuild/commit/6be5fd5908869e2b7bcec96987b0ac50c22c36d8))

## [0.26.4](https://github.com/wasmerio/anybuild/compare/v0.26.3...v0.26.4) (2026-08-04)


### Bug Fixes

* support Composer projects without lock files ([fc9ccdc](https://github.com/wasmerio/anybuild/commit/fc9ccdcc0a3c8d70a7744ae64c33501111651236))
* support Composer projects without lock files ([000c456](https://github.com/wasmerio/anybuild/commit/000c4560bfd56048cc1b75dd4bf5d9923fb7335e))

## [0.26.3](https://github.com/wasmerio/anybuild/compare/v0.26.2...v0.26.3) (2026-07-31)


### Bug Fixes

* **release:** prevent draft release PR race ([714d739](https://github.com/wasmerio/anybuild/commit/714d7394b449ae2a56f8d1531be42d5c397aca67))
* **release:** prevent draft release PR race ([7313b89](https://github.com/wasmerio/anybuild/commit/7313b895d6ba21855fe487994b9b990609bce113))

## [0.26.2](https://github.com/wasmerio/anybuild/compare/v0.26.1...v0.26.2) (2026-07-31)


### Bug Fixes

* **release:** preserve release boundary and add CRA e2e fixture ([c516f2f](https://github.com/wasmerio/anybuild/commit/c516f2ff8e006fffe1adbd544999e36370036bb5))
* **release:** track a single workspace release ([20c373d](https://github.com/wasmerio/anybuild/commit/20c373db707de973b7d5a86e3c6c5eabb0b30ecf))

## [0.26.1](https://github.com/wasmerio/anybuild/compare/v0.26.0...v0.26.1) (2026-07-30)


### Bug Fixes

* **node-static:** prefer framework output directory ([#78](https://github.com/wasmerio/anybuild/issues/78)) ([b9333c9](https://github.com/wasmerio/anybuild/commit/b9333c9e0fe86d8e839340848a7fea03b50df4b9))

## [0.26.0](https://github.com/wasmerio/anybuild/compare/v0.25.0...v0.26.0) (2026-07-27)


### Features

* Node python improvements ([#67](https://github.com/wasmerio/anybuild/issues/67)) ([e76e8e1](https://github.com/wasmerio/anybuild/commit/e76e8e148029891ceefa3ea1ec033345c03c9751))
* **release:** GH Releases of binaries & installer ([#70](https://github.com/wasmerio/anybuild/issues/70)) ([7bc6109](https://github.com/wasmerio/anybuild/commit/7bc61098f213df07de7431a7601164596453b1c2))
* update phpix to 0.3.0-rc.2 ([6303bd5](https://github.com/wasmerio/anybuild/commit/6303bd5ef2ccfc9b7b733db5067a041e462750b3))


### Bug Fixes

* add sqlite headers for Django Docker builds, latest phpix ([#47](https://github.com/wasmerio/anybuild/issues/47)) ([2adae4c](https://github.com/wasmerio/anybuild/commit/2adae4ccd2cc194a5161733cc47b4300b07a2af0))
* bump EdgeJS QuickJS to 0.0.6 ([33ee878](https://github.com/wasmerio/anybuild/commit/33ee878264efd72076577d570b1af711054c2176))
* Fix release please and improved WordPress theme/plugins support ([4578f85](https://github.com/wasmerio/anybuild/commit/4578f85800f82c9e44c699944f5ffab44e1f0247))
* Fixed config updating for Wasmer ([5a582bc](https://github.com/wasmerio/anybuild/commit/5a582bc0a709a59d324530dbfbae3837e35d6cef))
* **release:** support linked Cargo workspace versions ([2668815](https://github.com/wasmerio/anybuild/commit/26688154a06f89c4a3c3d666b40bece2bc7f7ed8))
* Speed up PyPI releases ([f9c8164](https://github.com/wasmerio/anybuild/commit/f9c81645286d8c90be5856c7152a14ae49320903))
* Trying to fix release please ([274cc37](https://github.com/wasmerio/anybuild/commit/274cc37629c0d322267bf130003175c0e0bb5a87))
* Updated edgejs dependency to 0.1.0 ([48e4c3a](https://github.com/wasmerio/anybuild/commit/48e4c3ae33f153a206f77ee0168d4d8826218f97))
* Updated phpix to 0.3.0-rc.1 ([85e0eb2](https://github.com/wasmerio/anybuild/commit/85e0eb2805dee4160186a5a07bd35690c09e3615))
* Updated phpix to 0.3.0-rc.1 & improved CI speed ([99e631d](https://github.com/wasmerio/anybuild/commit/99e631d2c9d6987a276eeab6967e21aff3d6c822))
* use next-bundle 1.0.0 for Next.js builds ([f470f87](https://github.com/wasmerio/anybuild/commit/f470f87104f13ff6aea4128c8bf73a1ec513f997))
* use the flag as precompile_edgejs ([76fa80c](https://github.com/wasmerio/anybuild/commit/76fa80c2dbae903bb645d79d91cee6d320d4008e))
* Wasmer build annotations ([#64](https://github.com/wasmerio/anybuild/issues/64)) ([c433db7](https://github.com/wasmerio/anybuild/commit/c433db7f4edc9d24585e0b9ef2760613dc7359a1))
* **wasmer:** update edgejs-quickjs to 0.0.7 ([95d7c54](https://github.com/wasmerio/anybuild/commit/95d7c543178a5195b6208b7e30be578f48d1f997))
* WP setup failing on rewrite structure ([f487537](https://github.com/wasmerio/anybuild/commit/f487537cff26e57d6cef7951c45c53a0b82202b4))
* WP setup failing on rewrite structure ([54ddafe](https://github.com/wasmerio/anybuild/commit/54ddafe609697926f965f699b80b522fffc99f48))

## [0.25.0](https://github.com/wasmerio/anybuild/compare/v0.24.0...v0.25.0) (2026-07-27)


### Features

* Node python improvements ([#67](https://github.com/wasmerio/anybuild/issues/67)) ([e76e8e1](https://github.com/wasmerio/anybuild/commit/e76e8e148029891ceefa3ea1ec033345c03c9751))
* **release:** GH Releases of binaries & installer ([#70](https://github.com/wasmerio/anybuild/issues/70)) ([7bc6109](https://github.com/wasmerio/anybuild/commit/7bc61098f213df07de7431a7601164596453b1c2))
* update phpix to 0.3.0-rc.2 ([6303bd5](https://github.com/wasmerio/anybuild/commit/6303bd5ef2ccfc9b7b733db5067a041e462750b3))


### Bug Fixes

* add sqlite headers for Django Docker builds, latest phpix ([#47](https://github.com/wasmerio/anybuild/issues/47)) ([2adae4c](https://github.com/wasmerio/anybuild/commit/2adae4ccd2cc194a5161733cc47b4300b07a2af0))
* bump EdgeJS QuickJS to 0.0.6 ([33ee878](https://github.com/wasmerio/anybuild/commit/33ee878264efd72076577d570b1af711054c2176))
* Fix release please and improved WordPress theme/plugins support ([4578f85](https://github.com/wasmerio/anybuild/commit/4578f85800f82c9e44c699944f5ffab44e1f0247))
* Fixed config updating for Wasmer ([5a582bc](https://github.com/wasmerio/anybuild/commit/5a582bc0a709a59d324530dbfbae3837e35d6cef))
* **release:** support linked Cargo workspace versions ([2668815](https://github.com/wasmerio/anybuild/commit/26688154a06f89c4a3c3d666b40bece2bc7f7ed8))
* Speed up PyPI releases ([f9c8164](https://github.com/wasmerio/anybuild/commit/f9c81645286d8c90be5856c7152a14ae49320903))
* Trying to fix release please ([274cc37](https://github.com/wasmerio/anybuild/commit/274cc37629c0d322267bf130003175c0e0bb5a87))
* Updated edgejs dependency to 0.1.0 ([48e4c3a](https://github.com/wasmerio/anybuild/commit/48e4c3ae33f153a206f77ee0168d4d8826218f97))
* Updated phpix to 0.3.0-rc.1 ([85e0eb2](https://github.com/wasmerio/anybuild/commit/85e0eb2805dee4160186a5a07bd35690c09e3615))
* Updated phpix to 0.3.0-rc.1 & improved CI speed ([99e631d](https://github.com/wasmerio/anybuild/commit/99e631d2c9d6987a276eeab6967e21aff3d6c822))
* use next-bundle 1.0.0 for Next.js builds ([f470f87](https://github.com/wasmerio/anybuild/commit/f470f87104f13ff6aea4128c8bf73a1ec513f997))
* use the flag as precompile_edgejs ([76fa80c](https://github.com/wasmerio/anybuild/commit/76fa80c2dbae903bb645d79d91cee6d320d4008e))
* Wasmer build annotations ([#64](https://github.com/wasmerio/anybuild/issues/64)) ([c433db7](https://github.com/wasmerio/anybuild/commit/c433db7f4edc9d24585e0b9ef2760613dc7359a1))
* **wasmer:** update edgejs-quickjs to 0.0.7 ([95d7c54](https://github.com/wasmerio/anybuild/commit/95d7c543178a5195b6208b7e30be578f48d1f997))
* WP setup failing on rewrite structure ([f487537](https://github.com/wasmerio/anybuild/commit/f487537cff26e57d6cef7951c45c53a0b82202b4))
* WP setup failing on rewrite structure ([54ddafe](https://github.com/wasmerio/anybuild/commit/54ddafe609697926f965f699b80b522fffc99f48))

## [0.24.0](https://github.com/wasmerio/anybuild/compare/v0.23.0...v0.24.0) (2026-07-27)


### Features

* **release:** GH Releases of binaries & installer ([#70](https://github.com/wasmerio/anybuild/issues/70)) ([7bc6109](https://github.com/wasmerio/anybuild/commit/7bc61098f213df07de7431a7601164596453b1c2))


### Bug Fixes

* **release:** support linked Cargo workspace versions ([2668815](https://github.com/wasmerio/anybuild/commit/26688154a06f89c4a3c3d666b40bece2bc7f7ed8))

## [0.23.0](https://github.com/wasmerio/shipit/compare/v0.22.2...v0.23.0) (2026-07-23)


### Features

* Node python improvements ([#67](https://github.com/wasmerio/shipit/issues/67)) ([e76e8e1](https://github.com/wasmerio/shipit/commit/e76e8e148029891ceefa3ea1ec033345c03c9751))

## [0.22.2](https://github.com/wasmerio/shipit/compare/v0.22.1...v0.22.2) (2026-07-23)


### Bug Fixes

* Fixed config updating for Wasmer ([5a582bc](https://github.com/wasmerio/shipit/commit/5a582bc0a709a59d324530dbfbae3837e35d6cef))
* Updated edgejs dependency to 0.1.0 ([48e4c3a](https://github.com/wasmerio/shipit/commit/48e4c3ae33f153a206f77ee0168d4d8826218f97))
* WP setup failing on rewrite structure ([f487537](https://github.com/wasmerio/shipit/commit/f487537cff26e57d6cef7951c45c53a0b82202b4))

## [0.22.1](https://github.com/wasmerio/shipit/compare/v0.22.0...v0.22.1) (2026-07-17)


### Bug Fixes

* Wasmer build annotations ([#64](https://github.com/wasmerio/shipit/issues/64)) ([c433db7](https://github.com/wasmerio/shipit/commit/c433db7f4edc9d24585e0b9ef2760613dc7359a1))

## [0.22.0](https://github.com/wasmerio/shipit/compare/v0.21.7...v0.22.0) (2026-07-16)


### Features

* update phpix to 0.3.0-rc.2 ([6303bd5](https://github.com/wasmerio/shipit/commit/6303bd5ef2ccfc9b7b733db5067a041e462750b3))

## [0.21.7](https://github.com/wasmerio/shipit/compare/v0.21.6...v0.21.7) (2026-07-08)


### Bug Fixes

* Updated phpix to 0.3.0-rc.1 ([85e0eb2](https://github.com/wasmerio/shipit/commit/85e0eb2805dee4160186a5a07bd35690c09e3615))
* Updated phpix to 0.3.0-rc.1 & improved CI speed ([99e631d](https://github.com/wasmerio/shipit/commit/99e631d2c9d6987a276eeab6967e21aff3d6c822))

## [0.21.6](https://github.com/wasmerio/shipit/compare/v0.21.5...v0.21.6) (2026-07-06)


### Bug Fixes

* **wasmer:** update edgejs-quickjs to 0.0.7 ([95d7c54](https://github.com/wasmerio/shipit/commit/95d7c543178a5195b6208b7e30be578f48d1f997))

## [0.21.5](https://github.com/wasmerio/shipit/compare/v0.21.4...v0.21.5) (2026-06-30)


### Bug Fixes

* bump EdgeJS QuickJS to 0.0.6 ([33ee878](https://github.com/wasmerio/shipit/commit/33ee878264efd72076577d570b1af711054c2176))
* Speed up PyPI releases ([f9c8164](https://github.com/wasmerio/shipit/commit/f9c81645286d8c90be5856c7152a14ae49320903))
* use the flag as precompile_edgejs ([76fa80c](https://github.com/wasmerio/shipit/commit/76fa80c2dbae903bb645d79d91cee6d320d4008e))

## [0.21.4](https://github.com/wasmerio/shipit/compare/v0.21.3...v0.21.4) (2026-06-26)


### Bug Fixes

* use next-bundle 1.0.0 for Next.js builds ([f470f87](https://github.com/wasmerio/shipit/commit/f470f87104f13ff6aea4128c8bf73a1ec513f997))

## [0.21.3](https://github.com/wasmerio/shipit/compare/v0.21.2...v0.21.3) (2026-06-25)


### Bug Fixes

* add sqlite headers for Django Docker builds, latest phpix ([#47](https://github.com/wasmerio/shipit/issues/47)) ([2adae4c](https://github.com/wasmerio/shipit/commit/2adae4ccd2cc194a5161733cc47b4300b07a2af0))
* **ci:** correct source version regex in publish workflow ([6a064b7](https://github.com/wasmerio/shipit/commit/6a064b77f7fdd2a61d979c101cab61548be0a877))
* Fix release please and improved WordPress theme/plugins support ([4578f85](https://github.com/wasmerio/shipit/commit/4578f85800f82c9e44c699944f5ffab44e1f0247))
* **php:** Disable memory leak reporting ([bf673b5](https://github.com/wasmerio/shipit/commit/bf673b5cabfefa919d34fbc0105c72490277ad6f))
* **phpix:** Restore the got_rewrite filter for WP + phpix ([9379fa0](https://github.com/wasmerio/shipit/commit/9379fa065d326e92f7896bd8ef52d70dcaee1bb6))
* pin php to a version that its artifact is available ([ba8af3d](https://github.com/wasmerio/shipit/commit/ba8af3d02ab1e2f393b1d6b8c3307274f45f7a71))
* Trying to fix release please ([274cc37](https://github.com/wasmerio/shipit/commit/274cc37629c0d322267bf130003175c0e0bb5a87))
* **wordpress:** Improve HTTPS detection in wp-config.php ([0d8ebca](https://github.com/wasmerio/shipit/commit/0d8ebca3117bc9d3d7e41764dfc4269f7d2cb0fd))
* **wordpress:** Improve HTTPS detection in wp-config.php ([b071c5a](https://github.com/wasmerio/shipit/commit/b071c5a5f0342aac2727d4d85f3e1af1583bdb78))


### Dependencies

* Upgrade phpix version ([edc911a](https://github.com/wasmerio/shipit/commit/edc911a91fff917675f4a14fc82f6db3e1a89986))
