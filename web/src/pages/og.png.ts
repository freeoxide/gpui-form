import type { APIRoute } from "astro";
import { ogCard } from "#src/lib/og.ts";
import site from "#src/site.ts";

export const GET: APIRoute = () => ogCard({ title: "Typed forms for GPUI.", description: site.tagline }, true);
