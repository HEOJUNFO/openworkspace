/*
 * A person's own picture made ready to stand under a desk, apart from the browser so that it is tested without one.
 * The built-in pictures were made pale by hand. This one is whatever the person has, a night sky or a snowfield, so how
 * much it is covered comes from how bright it is: the words on it stay readable, and it does not glare in the dark.
 */

/** What a picture's own brightness asks for, each a share from 0 to 1. */
export interface Tones {
  /** How much of the page's ground lies over the picture in the dark theme. In the light theme one share suits every picture. */
  dark: number;
  /** How much of a glass card is the card in the light theme. In the dark theme one share suits every picture. */
  card: number;
}

/** How bright a share of the picture is once the glass has lifted it, as `filter` does in desk.css. */
export const lifted = (luma: number) => ((luma - .5) * .4 + .5) * 1.4;

const between = (low: number, value: number, high: number) => Math.min(high, Math.max(low, value));

/** Reads brightness from pixels in the order red, green, blue, alpha, as a small canvas gives them. */
export function tones(pixels: ArrayLike<number>): Tones {
  const luma: number[] = [];
  for (let at = 0; at < pixels.length; at += 4) luma.push((.2126 * pixels[at] + .7152 * pixels[at + 1] + .0722 * pixels[at + 2]) / 255);
  luma.sort((left, right) => left - right);
  const mean = luma.reduce((sum, each) => sum + each, 0) / luma.length;
  const darkest = luma[Math.floor(luma.length * .02)];
  return {
    // Brings the middle of the picture to where the built-in ones have theirs.
    dark: between(.35, (mean - .245) / (mean - .03), .78),
    // A card at least this bright looks clean over a dark picture, and the faintest words on it keep 4.5:1 from .87 on.
    card: between(.62, (.885 - lifted(darkest)) / (1 - lifted(darkest)), .82),
  };
}

/** Blurs small pixels in place, along the rows and then along the columns, twice. */
export function soften(pixels: Uint8ClampedArray, width: number, height: number, radius = 4) {
  const line = new Float32Array(Math.max(width, height));
  const run = (start: number, step: number, count: number) => {
    let sum = 0;
    const at = (index: number) => pixels[start + between(0, index, count - 1) * step];
    for (let index = -radius; index <= radius; index++) sum += at(index);
    for (let index = 0; index < count; index++) {
      line[index] = sum / (2 * radius + 1);
      sum += at(index + radius + 1) - at(index - radius);
    }
    for (let index = 0; index < count; index++) pixels[start + index * step] = line[index];
  };
  for (let pass = 0; pass < 2; pass++) {
    for (let channel = 0; channel < 3; channel++) {
      for (let y = 0; y < height; y++) run(y * width * 4 + channel, 4, width);
      for (let x = 0; x < width; x++) run(x * 4 + channel, width * 4, height);
    }
  }
  return pixels;
}
