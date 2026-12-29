import type { Metadata, Viewport } from "next";
import { GeistSans } from "geist/font/sans";
import { GeistMono } from "geist/font/mono";
import { Instrument_Serif } from "next/font/google";
import { LINKS, SITE, SITE_URL } from "@/utils/main.util";
import "./globals.css";

const instrumentSerif = Instrument_Serif({
  subsets: ["latin"],
  weight: "400",
  style: ["normal", "italic"],
  variable: "--font-instrument-serif",
  display: "swap",
});

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: "Cursor Lock — One pointer. Any monitor.",
  description:
    "Cursor Lock keeps your mouse on the display where your game is running — whether you have three monitors or five. Open source, rebuilt in Rust for Windows 10 and 11.",
  applicationName: SITE.name,
  keywords: [
    "Cursor Lock",
    "cursor lock Windows",
    "multi-monitor cursor lock",
    "lock mouse to monitor",
    "open source cursor lock",
    "Rust cursor lock",
    "game cursor lock",
  ],
  authors: [{ name: SITE.authorName, url: LINKS.authorWebsite }],
  creator: SITE.authorName,
  alternates: { canonical: "/" },
  openGraph: {
    type: "website",
    url: "/",
    siteName: "Cursor Lock",
    title: "Cursor Lock — One pointer. Any monitor.",
    description:
      "Keep your cursor on the monitor your game is running on. Three displays, five displays, or however many you have. Open source, rebuilt in Rust for speed.",
    images: [
      {
        url: "/og.png",
        width: 1200,
        height: 630,
        alt: "Cursor Lock — One pointer. Any monitor. A five-display preview with the cursor locked to the middle screen, rebuilt in Rust for speed.",
      },
    ],
  },
  twitter: {
    card: "summary_large_image",
    title: "Cursor Lock — One pointer. Any monitor.",
    description:
      "Keep your cursor on the monitor your game is running on. Open source, rebuilt in Rust for Windows.",
    images: ["/og.png"],
  },
  icons: {
    icon: [{ url: "/icon.svg", type: "image/svg+xml" }],
    apple: [{ url: "/icon.svg" }],
  },
};

export const viewport: Viewport = {
  themeColor: "#0c0a09",
  colorScheme: "dark",
  width: "device-width",
  initialScale: 1,
};

export default function RootLayout({
  children,
}: Readonly<{ children: React.ReactNode }>) {
  return (
    <html
      lang="en"
      className={`${GeistSans.variable} ${GeistMono.variable} ${instrumentSerif.variable}`}
    >
      <body>{children}</body>
    </html>
  );
}
