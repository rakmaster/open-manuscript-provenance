<template>
  <svg
    class="art"
    viewBox="0 0 560 470"
    fill="none"
    aria-hidden="true"
    stroke-linejoin="round"
    stroke-linecap="round"
  >
    <defs>
      <pattern id="dots" width="15" height="15" patternUnits="userSpaceOnUse">
        <circle cx="2" cy="2" r=".8" fill="#508882" opacity=".38" />
      </pattern>
      <pattern
        id="hatch"
        width="4"
        height="4"
        patternUnits="userSpaceOnUse"
        patternTransform="rotate(32)"
      >
        <path d="M0 0V4" stroke="#458480" stroke-width=".9" />
      </pattern>
      <linearGradient id="paper" x2=".8" y2=".8">
        <stop stop-color="#e0eeea" />
        <stop offset=".6" stop-color="#fffcf3" />
        <stop offset="1" stop-color="#f5efe0" />
      </linearGradient>
      <linearGradient id="wash" x2="1" y2=".2">
        <stop stop-color="#b4d5ce" />
        <stop offset="1" stop-color="#ebf3ee" />
      </linearGradient>
      <g id="anchor">
        <circle r="9" fill="#faf9f5" stroke="#42817a" />
        <circle r="4" fill="#14635f" />
      </g>
      <path id="star" d="M0 -10Q1 0 8 0Q0 1 0 10Q-1 0 -8 0Q0 -1 0 -10" fill="#b68037" />
      <g id="sheet" stroke="#196862">
        <path d="M0 0H230V280H0Z" fill="url(#wash)" stroke-width="1.5" />
        <path d="M0 0H230V280H0Z" fill="url(#hatch)" opacity=".45" />
        <path d="M0 280H230V0" transform="translate(0 -4)" stroke-width="1.3" />
        <path d="M0 0V280H230V0Z" transform="translate(0 -8)" fill="url(#paper)" stroke-width="1.65" />
        <path
          v-for="i in 18"
          :key="i"
          :d="'M22 ' + (12 + i * 12) + 'h' + (i % 5 === 0 ? 120 : 185)"
          stroke-width="1.45"
          opacity=".54"
        />
      </g>
    </defs>
    <rect x="10" y="14" width="532" height="444" fill="url(#dots)" />
    <g stroke="#79a8a0" stroke-width=".9">
      <circle cx="278" cy="234" r="194" stroke-dasharray="3 6" />
      <ellipse cx="278" cy="234" rx="264" ry="126" transform="rotate(-31 278 234)" />
      <path d="M28 280H530M277 7V458M61 134H516" stroke-dasharray="2 6" />
      <path
        v-for="[x, y] in [
          [52, 88],
          [490, 86],
          [75, 389],
          [498, 358],
          [270, 42],
        ]"
        :key="x"
        :transform="'translate(' + x + ' ' + y + ')'"
        d="M-5 0H5M0 -5V5"
        stroke-width="1.4"
      />
    </g>
    <g transform="matrix(.98 .41 -.63 .464 251 199)">
      <rect y="17" width="230" height="280" fill="url(#hatch)" opacity=".65" />
      <use href="#sheet" />
    </g>
    <g transform="matrix(.98 .41 -.63 .464 251 142)"><use href="#sheet" /></g>
    <g transform="matrix(.98 .41 -.63 .464 251 85)">
      <use href="#sheet" />
      <rect
        x="0"
        y="-8"
        width="230"
        height="280"
        fill="url(#paper)"
        stroke="#165e59"
        stroke-width="1.8"
      />
      <g fill="#266963">
        <path d="M24 20h67v5H24zM24 32h105v2H24z" />
        <path
          v-for="i in 12"
          :key="i"
          :d="
            'M24 ' +
            (48 + i * 11 + (i > 5 ? 10 : 0)) +
            'h' +
            [181, 169, 178, 182, 105, 180, 178, 166, 181, 155, 179, 97][i - 1]
          "
          stroke="#437e76"
          stroke-width="2"
        />
        <path
          d="M25 217c36-12 58-25 41-17-22 11-42 46-26 38 12-6 31-40 27-35-7 8-19 36 8 18 17-12-3 13 16 3q8-4 12 0t22-3"
          stroke="#125854"
          stroke-width="2.4"
          fill="none"
        />
        <path d="M24 249h182M24 6h182" stroke="#b99554" stroke-width="1.2" />
      </g>
    </g>
    <g stroke="#14635f" stroke-width="1.35">
      <path d="M75 210v114" stroke-dasharray="2 4" />
      <path d="M75 211v114M476 175v89" stroke-dasharray="3 4" />
    </g>
    <use v-for="y in [211, 268, 325]" :key="y" href="#anchor" x="75" :y="y" />
    <use href="#anchor" x="476" y="175" />
    <use href="#anchor" x="476" y="232" />
    <use href="#star" x="155" y="78" />
    <use href="#star" x="494" y="133" />
    <use href="#star" x="142" y="376" />
    <g transform="translate(420 316)">
      <circle r="76" fill="#faf9f5" stroke="#b99759" stroke-width="1.2" />
      <circle r="70" fill="#0c5956" stroke="#0c5956" stroke-width="3" />
      <circle r="65" stroke="#fff8e5" stroke-width=".9" />
      <path
        v-for="i in 96"
        :key="i"
        :transform="'rotate(' + i * 3.75 + ')'"
        d="M0 -61V-55"
        stroke="#ebdab1"
        stroke-width="1.3"
      />
      <circle r="50" stroke="#f1e6cb" />
      <path d="M-24 1l16 16L25-18" stroke="#fffcf1" stroke-width="7" />
    </g>
  </svg>
</template>
