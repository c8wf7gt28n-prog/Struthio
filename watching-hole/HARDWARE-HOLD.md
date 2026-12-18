# Before ordering the five boards

**Hold fabrication.** One screen size survived three different electronics proposals. The drawings show an earlier proposal. There is no completed routed board release in the submitted ZIP.

| Evidence | Processor and memory | What to take forward |
| --- | --- | --- |
| Drawings and `code/hardware/BOM_sealed.csv.txt` | STM32U535, 512 MB storage, 65 mAh pouch, piezo | Keep as a geometry study of the 97.9 × 57 × 3.1 mm idea. Its wiring belongs to this version. |
| `notes/council/hw4_package.txt` | STM32L452, 256 MB storage, four MS920SE cells, silent | A cost proposal for roughly 103 × 58 × 4.8 mm. The supplied memo ends at section 8. Its planned independent checks are absent. |
| Supplied art bible, pages 6–9 | STM32U575, 128 MB story image inside 512 MB storage | Keep the shadow art and film edges. The full-frame memory plan applies only to the larger design. |

## Two decisions that save a redesign

**1. Keep the art independent of the chip.** At one bit, 800 × 480 pixels occupy 48,000 bytes. The PDF budgets three such buffers. Adding the retained state, decoding window, cache and stack yields about 341 KiB total. The other processors provide 160 KiB (L452) and 272 KiB of main SRAM (U535), so those allocations cannot transfer unchanged. Prototype the archived strip compositor first. A 16-row strip alone is 1,600 bytes. Measure the entire application, including stack, previous-frame handling and the story engine. The archive’s 16.6 KB renderer estimate covers only one subsystem.

**2. Reopen the energy store.** The lower-cost draft proposes four rechargeable MS920SE cells in parallel under a capped, coated back. SII asks for consultation before using multiple cells in parallel and warns against using adhesive or coating to make its cells airtight. SII also excludes direct sun. No evidence here establishes that a cap makes that construction acceptable. Keep the portless goal and set aside this particular assembly pending written confirmation or a different qualified design.

The team’s own risk note, `notes/council/hw4_store.txt` section 7, calls the refresh pulse estimate a guess. Obtain a supported pulse-current profile for the proposed cell assembly and compare it with the panel’s full-refresh demand at low charge. Confirm the assembler can fit and ship it. Verify the actual ribbon orientation and pin 1 before freezing the connector. Then issue one matching schematic, pin map, stack drawing, current budget and parts list. Electrical and layout checks still precede a fabrication release.

The five units, no owner soldering, straightforward assembly and a week of play away from light are design targets. No physical sample, autonomy measurement or approved encapsulation process is established by this checkpoint.

## Manufacturer references

- [SII Microbattery catalogue, printed page 26, cautions 3, 4 and 8](https://www.sii.co.jp/hubfs/40217095/MicroBattery_E_20230330_rev05-security.pdf#page=26)
- [ST STM32L452 datasheet, section 3.5](https://www.st.com/resource/en/datasheet/stm32l452ce.pdf#page=19)
- [ST AN5020, table 5, SRAM availability by STM32U5 line](https://www.st.com/content/en/technical-documents/an5020-introduction-to-digital-camera-interface-dcmi-for-stm32-mcus-stmicroelectronics_asset/chunk-002-topic-an5020-dcmi-smart-archi.html)
