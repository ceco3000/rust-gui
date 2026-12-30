fn main() {
    let _ = rgui_lang::style! { "
        .root { display: flex; flex-direction: column; gap: 12px; padding: 16px; }
        #primary { width: 180px; height: 44px; background-color: #2563eb; border-radius: 8px; }
        Column .active { background-color: #16a34a; border-width: 2px; border-color: #ffffff; }
        .layout {
            margin: 8px;
            min-width: 20px; max-width: 200px;
            min-height: 10px; max-height: 100px;
            flex-grow: 1; flex-shrink: 0.5;
            flex-basis: 120px;
            justify-content: space-evenly;
            align-items: center;
        }
        .auto { flex-basis: auto; justify-content: space-around; align-items: stretch; }
        .multi-line {
            flex-wrap: wrap-reverse;
            align-content: space-evenly;
            align-self: flex-end;
            order: -2147483648;
        }
        .box-model {
            box-sizing: border-box;
            width: 50%;
            height: 120px;
            min-width: 40;
            max-width: 90%;
            min-height: 10%;
            max-height: 80px;
            gap: 10px;
            row-gap: 5%;
            column-gap: 2.5px;
        }
        .content-box { box-sizing: content-box; }
        .overflow-visible { overflow: visible; }
        .overflow-clip { overflow: clip; }
        .overflow-hidden { overflow: hidden; }
        .overflow-scroll { overflow: scroll; }
        .overflow-auto { overflow: auto; }
        .overflow-last-wins { overflow: visible; overflow: hidden; overflow: visible; }
        .overflow-scroll-last-wins { overflow: visible; overflow: scroll; overflow: auto; overflow: hidden; }
        .overflow-per-axis-shorthand-then-axis { overflow: hidden; overflow-x: visible; }
        .overflow-per-axis-axis-then-shorthand { overflow-x: scroll; overflow: auto; }
        .overflow-per-axis-mixed { overflow-x: hidden; overflow-y: visible; }
        .overflow-clip-per-axis { overflow-x: clip; overflow-y: clip; overflow-clip-margin: 0; }
        .overflow-clip-margin { overflow: clip; overflow-clip-margin: 4; }
        .overflow-clip-margin-px { overflow: clip; overflow-clip-margin: 12.5px; }
        .overflow-clip-margin-repeated { overflow-clip-margin: 3; overflow-clip-margin: 7.5px; }
        .z-index-values {
            z-index: auto;
            z-index: -2147483648;
            z-index: +2147483647;
            z-index: 0;
        }
        .z-index-last-wins { z-index: 4; z-index: +0; z-index: -0; z-index: 007; }
        .position-static { position: static; top: 10px; }
        .position-relative {
            position: relative;
            top: auto;
            right: +12px;
            bottom: -1.5;
            left: -25%;
        }
        .position-absolute {
            position: absolute;
            top: auto;
            right: +10px;
            bottom: -1.5;
            left: -25%;
        }
        .position-absolute-last-wins {
            position: relative;
            position: absolute;
        }
        .position-fixed {
            position: relative;
            top: +8px;
            right: auto;
            bottom: -25%;
            left: 10px;
            position: fixed;
        }
        .position-override {
            position: relative;
            top: 007px;
            right: .5%;
            bottom: +0;
            left: -0.0%;
            position: static;
            top: auto;
        }
        .position-sticky {
            position: relative;
            top: +8px;
            right: auto;
            bottom: -25%;
            left: 10px;
            position: sticky;
        }
    " };
}
