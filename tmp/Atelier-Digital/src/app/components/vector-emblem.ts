import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { VECTOR_ASSETS } from '../data/vector-library.data';
import { VectorAssetItem, VectorPrimitive, VisualStyleTokens } from '../models/studio.models';

@Component({
  selector: 'app-vector-emblem',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <svg
      [attr.width]="size()"
      [attr.height]="size()"
      viewBox="0 0 64 64"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      class="shrink-0 overflow-visible"
      [attr.aria-label]="asset().name"
      role="img"
    >
      @for (p of asset().primitives; track $index) {
        @switch (p.kind) {
          @case ('path') {
            <path
              [attr.d]="p.d"
              [attr.fill]="resolveColor(p.fillMode)"
              [attr.stroke]="resolveColor(p.strokeMode)"
              [attr.stroke-width]="p.strokeWidth ? p.strokeWidth * strokeScale() : null"
              [attr.opacity]="p.opacity ?? 1"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          }
          @case ('circle') {
            <circle
              [attr.cx]="p.cx"
              [attr.cy]="p.cy"
              [attr.r]="p.r"
              [attr.fill]="resolveColor(p.fillMode)"
              [attr.stroke]="resolveColor(p.strokeMode)"
              [attr.stroke-width]="p.strokeWidth ? p.strokeWidth * strokeScale() : null"
              [attr.opacity]="p.opacity ?? 1"
            />
          }
          @case ('rect') {
            <rect
              [attr.x]="p.x"
              [attr.y]="p.y"
              [attr.width]="p.width"
              [attr.height]="p.height"
              [attr.rx]="p.rx ?? 0"
              [attr.fill]="resolveColor(p.fillMode)"
              [attr.stroke]="resolveColor(p.strokeMode)"
              [attr.stroke-width]="p.strokeWidth ? p.strokeWidth * strokeScale() : null"
              [attr.opacity]="p.opacity ?? 1"
            />
          }
          @case ('polygon') {
            <polygon
              [attr.points]="p.points"
              [attr.fill]="resolveColor(p.fillMode)"
              [attr.stroke]="resolveColor(p.strokeMode)"
              [attr.stroke-width]="p.strokeWidth ? p.strokeWidth * strokeScale() : null"
              [attr.opacity]="p.opacity ?? 1"
              stroke-linejoin="round"
            />
          }
        }
      }
    </svg>
  `,
})
export class VectorEmblem {
  readonly assetId = input<string>('vec-atelier-crest');
  readonly tokens = input.required<VisualStyleTokens>();
  readonly size = input<number>(40);
  readonly strokeScale = input<number>(1);

  readonly asset = computed<VectorAssetItem>(() => {
    const id = this.assetId();
    return VECTOR_ASSETS.find((v) => v.id === id) ?? VECTOR_ASSETS[0];
  });

  resolveColor(mode?: VectorPrimitive['fillMode']): string {
    const t = this.tokens();
    switch (mode) {
      case 'accent':
        return t.accent;
      case 'secondary':
        return t.accentSecondary;
      case 'text':
        return t.text;
      default:
        return 'none';
    }
  }
}
