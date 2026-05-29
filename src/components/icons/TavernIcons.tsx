type IconProps = { className?: string; title?: string };

export function BeerMugIcon({ className, title }: IconProps) {
  return (
    <svg
      className={className}
      viewBox="0 0 24 24"
      width={20}
      height={20}
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden={title ? undefined : true}
      role={title ? "img" : undefined}
    >
      {title && <title>{title}</title>}
      <path
        d="M6 8h11v9a3 3 0 0 1-3 3H9a3 3 0 0 1-3-3V8Z"
        fill="currentColor"
        opacity={0.9}
      />
      <path
        d="M17 9h2.2a2 2 0 0 1 0 4H17"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
      />
      <path
        d="M8 5c0-1.5 1.2-2.5 2.5-2.5M11 5c0-1.5 1.2-2.5 2.5-2.5M14 5c0-1.5 1.2-2.5 2.5-2.5"
        stroke="currentColor"
        strokeWidth="1.2"
        strokeLinecap="round"
        opacity={0.75}
      />
      <rect x="7" y="11" width="2" height="3" rx="0.5" fill="#f4e8d4" opacity={0.35} />
      <rect x="10.5" y="10" width="2" height="4" rx="0.5" fill="#f4e8d4" opacity={0.25} />
    </svg>
  );
}

export function SleepMaskIcon({ className, title }: IconProps) {
  return (
    <svg
      className={className}
      viewBox="0 0 24 24"
      width={20}
      height={20}
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden={title ? undefined : true}
      role={title ? "img" : undefined}
    >
      {title && <title>{title}</title>}
      <path
        d="M3 12c2.5-3 5-4.5 9-4.5s6.5 1.5 9 4.5c-2.5 3-5 4.5-9 4.5S5.5 15 3 12Z"
        fill="currentColor"
        opacity={0.92}
      />
      <path
        d="M3 12h18"
        stroke="#1a120c"
        strokeWidth="1.2"
        strokeLinecap="round"
        opacity={0.35}
      />
      <path
        d="M3 12c2-2.2 4.2-3.5 7-4M21 12c-2-2.2-4.2-3.5-7-4"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinecap="round"
        opacity={0.5}
      />
      <circle cx="8" cy="11.5" r="0.8" fill="#f4e8d4" opacity={0.4} />
      <circle cx="16" cy="11.5" r="0.8" fill="#f4e8d4" opacity={0.4} />
    </svg>
  );
}
