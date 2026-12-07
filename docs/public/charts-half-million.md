---
title: Half a million points
description: Draw 500,000 generated readings in a RichView line chart, and time it on your own device.
styles: [scientific]
---

A RichView line chart can draw 500,000 points and still answer a pointer with the exact reading under it. Press the button to try it on your own device. The page loads no chart data until you do.

{{charts-half-million}}

## What you are looking at

The readings are generated, not measured. They stand for one greenhouse sensor that reports the temperature once a minute, from 1 January to 14 December 2026. The series has a slow rise and fall through the seasons, a swing each day, weather that drifts, sensor jitter, and now and then a vent that cools the greenhouse for a few minutes. A fixed recipe makes the same numbers for every reader, so two people can compare what they see.

At full width one pixel column covers hundreds of readings, so the chart draws the first, last, lowest and highest reading of each column, and more of them as you zoom in. Every reading stays available at its exact value: the readout shows the one under the pointer, and the CSV download holds all of them.

## What the time means

The time under the chart runs from your press to the first frame that shows the chart. It includes loading the chart engine and the readings, preparing them and drawing. It depends on your device, your browser and your connection, and it says nothing about another charting library.

## Try it

- Move the pointer along the chart, or touch it, to read the temperature at one minute.
- Drag across the chart to zoom in, and hold Shift while you drag to pan.
- Choose Reset zoom, or double-click the chart, to return to the whole record.

## On a phone or a small window

Phone and tablet browsers give a page far less memory than a computer does. On a touch screen, or in a window narrower than 600 pixels, the button loads the first 100,000 readings, which end on 11 March, and draws them the same way.

## Draw your own

The JavaScript package takes the readings as typed arrays, so a large series needs no row objects. The chart engine accepts at most 507,904 rows in the browser; the [JavaScript and React page](https://richview.ai/docs/charts-javascript#options-and-data) describes the data formats and that limit.
