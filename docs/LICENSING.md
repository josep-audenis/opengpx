# Licensing

Code, data and third-party assets carry **different** licenses. Licensing our code under
MIT does **not** change the license of any geographical data. Interpretations below are
the maintainer's, not legal advice. Facts: [`RESEARCH.md §4`](RESEARCH.md).

## 1. Source code: MIT

Everything in this repository except where noted is MIT ([`../LICENSE`](../LICENSE)).

Dependency rule: only permissively licensed dependencies (MIT, Apache-2.0, BSD, ISC,
Zlib, Unicode, CC0, MPL-2.0 for unmodified use). **No GPL/AGPL/LGPL** in shipped
artifacts. Enforced with `cargo deny` (M1.1) and a pnpm license check (M1.5).

Code adapted from other projects (e.g. BRouter MIT, GraphHopper Apache-2.0) must keep
its notice and be listed here:

| File | Adapted from | License |
|---|---|---|
| _none yet_ | | |

## 2. Routing tiles: ODbL 1.0

Our graph tiles are built from OpenStreetMap and are a **Derivative Database** under
ODbL §4.4. Therefore:

- The tiles are published **under ODbL 1.0**. Publishing the tiles themselves satisfies the
  §4.6 obligation to offer the derived database.
- The data site README and `manifest.json` state:
  > Contains data © OpenStreetMap contributors, available under the Open Database
  > License 1.0 — https://opendatacommons.org/licenses/odbl/1-0/
- The builder source (MIT) is public, which also documents how the database was derived.

## 3. Elevation sidecars: Copernicus DEM terms

Values sampled from Copernicus GLO-30 are modified Copernicus data. They are kept in
**separate files** from the ODbL graph, and the dataset README / About page must carry:

> Elevation: produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus
> Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and
> ESA; all rights reserved.
>
> The organisations in charge of the Copernicus programme by law or by delegation do not
> incur any liability for any use of the Copernicus WorldDEM-30.

Downstream users are bound by the same Copernicus terms; the data README says so. If ICGC
data is adopted (Phase 3): "Elevation: Institut Cartogràfic i Geològic de Catalunya
(ICGC), CC BY 4.0".

## 4. Basemap

Rendered by MapLibre GL JS (BSD-3) with OpenFreeMap tiles. Attribution: OpenMapTiles,
© OpenStreetMap contributors (mandatory), OpenFreeMap (optional, we include it).

## 5. In the web app

- Always visible map attribution (MapLibre attribution control; may collapse after
  interaction but stays reachable via the (i) control): **© OpenStreetMap contributors**
  linked to https://www.openstreetmap.org/copyright, OpenMapTiles, OpenFreeMap.
- About page: routing data ODbL statement (§2), Copernicus notice + liability sentence
  (§3), source-code license, privacy statement.

## 6. Exported files

Route results need no attribution under the OSMF Attribution Guidelines unless they form
a Derivative Database; a single route is very likely insubstantial. We attribute anyway
because it is free:

```xml
<metadata>
  <!-- GPX 1.1 XSD sequence: name, desc, author, copyright, link, time, ... -->
  <desc>Route computed with OpenGPX. Map data © OpenStreetMap contributors (ODbL).
Elevation produced using Copernicus WorldDEM-30 (estimated terrain elevation).</desc>
  <copyright author="OpenStreetMap contributors">
    <license>https://opendatacommons.org/licenses/odbl/1-0/</license>
  </copyright>
</metadata>
```

Bulk / systematic export of route data from our tiles (e.g. scripts generating thousands
of routes) may cumulatively form a Derivative Database; the CLI docs will note this.

## 7. Test fixtures

Small OSM-derived fixtures in `tests/fixtures/` are ODbL; each carries a note of its
source and date.
