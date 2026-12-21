import type { APIRoute } from "astro";
import { ogCard } from "../lib/og.ts";
import site from "../site.ts";

export const GET: APIRoute = () => ogCard("Typed forms for GPUI.", site.tagline);
