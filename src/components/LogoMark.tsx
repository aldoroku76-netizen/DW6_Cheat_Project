import type { SVGProps } from "react";

/**
 * Vector TR monogram mark matching logo-tr.png (circular frame + TR + terracotta arrow).
 */
export function LogoMark(props: SVGProps<SVGSVGElement>) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 128 128"
      fill="none"
      aria-hidden="true"
      {...props}
    >
      <circle cx="64" cy="64" r="56" stroke="currentColor" strokeWidth="3.5" />
      <path
        d="M36 47H58.5V52.5H50.2V83H44.3V52.5H36V47ZM62.5 47H75.2C82.4 47 86.8 50.8 86.8 57.1C86.8 61.9 84.3 65.2 79.9 66.5L88.1 83H81.4L73.9 67.5H68.4V83H62.5V47ZM68.4 52.3V62.3H74.8C78.7 62.3 80.9 60.4 80.9 57.2C80.9 54 78.7 52.3 74.8 52.3H68.4Z"
        fill="currentColor"
      />
      <path
        d="M84.5 29.5H98.5V43.5M98 30L82 46"
        stroke="#B07352"
        strokeWidth="4.4"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
