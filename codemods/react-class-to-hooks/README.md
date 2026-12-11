# react-class-to-hooks

Converts simple React class components to function components with hooks. A class is converted only when every part of it has an exact hooks equivalent. Otherwise the whole class is left as it is and listed in the workflow output with the reason, so nothing is half converted and nothing is guessed.

```jsx
// before: Panel.jsx
import React, { Component } from "react";
import PropTypes from "prop-types";

export default class Panel extends Component {
  static propTypes = { title: PropTypes.string, tone: PropTypes.string };

  static defaultProps = { tone: "neutral" };

  state = { open: false, width: window.innerWidth };

  componentDidMount() {
    window.addEventListener("resize", this.handleResize);
  }

  componentWillUnmount() {
    window.removeEventListener("resize", this.handleResize);
  }

  handleResize = () => {
    this.setState({ width: window.innerWidth });
  };

  toggle = () => {
    this.setState((state) => ({ open: !state.open }));
  };

  render() {
    const { title, tone, children } = this.props;
    return (
      <section className={`panel panel-${tone}`}>
        <button onClick={this.toggle}>{title}</button>
        {this.state.open && this.state.width > 600 && children}
      </section>
    );
  }
}

// after: Panel.jsx
import React, { useState, useEffect } from "react";
import PropTypes from "prop-types";

export default function Panel({ title, tone = "neutral", children }) {
  const [open, setOpen] = useState(false);
  const [width, setWidth] = useState(window.innerWidth);

  const handleResize = () => {
    setWidth(window.innerWidth);
  };

  const toggle = () => {
    setOpen((prevOpen) => !prevOpen);
  };

  useEffect(() => {
    window.addEventListener("resize", handleResize);
    return () => {
      window.removeEventListener("resize", handleResize);
    };
  }, []);

  return (
    <section className={`panel panel-${tone}`}>
      <button onClick={toggle}>{title}</button>
      {open && width > 600 && children}
    </section>
  );
}

Panel.propTypes = { title: PropTypes.string, tone: PropTypes.string };
```

## What it handles

- Classes that extend `Component`, `PureComponent`, `React.Component` or `React.PureComponent`, imported from `react` or required with `require("react")`. Default, named and plain declarations keep their export form. JS, JSX, TS and TSX.
- State, from a `state = {}` field or `this.state = {}` in the constructor, becomes one `useState` per key. An initial value that calls a function becomes a lazy initializer (`useState(() => compute())`), so it still runs once. A key that is never set gets no setter.
- `this.setState({ … })` becomes one setter call per key. `this.setState((state, props) => ({ … }))` becomes updater calls (`setCount((prevCount) => prevCount + 1)`) when each new value reads only its own key.
- `this.props.x` and destructures of `this.props` become a destructured parameter, or `props` when the whole object is used. In TypeScript, `Component<Props, State>` gives `props: Props`, and each `useState` takes its type from the `State` type.
- `defaultProps` become default values in the parameter pattern. Primitive values are inlined; objects, arrays and other expressions stay in one `const defaultProps` so each render gets the same object, as before.
- Class methods, arrow fields and constructor `bind` calls become inner functions.
- `createRef()` fields become `useRef`. Instance fields that hold values between renders (timers, subscriptions) become `useRef` when every read and write goes through methods, and `this.x` becomes `x.current`.
- `static contextType = Ctx` becomes `const context = useContext(Ctx)`.
- `PureComponent` becomes `memo(function Name(…) { … })`, which compares props the same way. A `PureComponent` with its own state already got the state check from `useState`, which skips a render when the value is unchanged.
- `componentDidMount` becomes `useEffect(…, [])` and `componentWillUnmount` becomes its cleanup, merged into one effect. `componentDidUpdate(prevProps, prevState)` becomes part of the mount effect only in the exact form `if (this.props.x !== prevProps.x) { … }` (`||` and `state` keys allowed) whose block repeats `componentDidMount`. The effect then lists those values as its dependencies, so it runs on mount and when they change, as the class did.
- `propTypes`, `displayName` and other static fields become assignments after the function. Comments on the class and its members are kept.
- Imports: `useState`, `useEffect`, `useRef`, `useContext` and `memo` are added to the existing `react` import, or used as `React.useState` with a namespace import. `Component`, `PureComponent` and `createRef` are removed when nothing else uses them.

A class rendered with `ref={…}` anywhere in the project is not converted, since the parent holds the instance. Files under `node_modules`, `dist`, `build`, `coverage` and `.next` are skipped. Running it twice changes nothing.

## What it leaves for review

The workflow output lists each class it left under `leftForReview` with a reason, and things to check in converted classes under `checkAfter`:

- Lifecycles with no hooks equivalent: `shouldComponentUpdate`, `getDerivedStateFromProps`, `getSnapshotBeforeUpdate`, error boundaries (`componentDidCatch`, `getDerivedStateFromError`), and the legacy and `UNSAFE_` lifecycles. `componentDidUpdate` in any other form, including one with no matching `componentDidMount`.
- `setState` with a callback, `this.state` read after a `setState` call in the same function (it now reads the old value, as it often did before), a computed key, a non-object argument, or an updater that reads other keys or `props` (`setState-callback`, `state-read-after-setState`, `setState-dynamic`, `setState-updater-*`).
- Mount effects whose functions read props or state later, from a timer or listener (`componentDidMount-reads-props-or-state-later`). With `[]` as the dependency, they would keep the first render's values. `componentWillUnmount` reading props or state, and an `async` or early-returning `componentDidMount`, for the same reason.
- `forceUpdate`, string refs, `this` passed to another function or stored, `this.props` or `this.state` assigned or mutated, methods reassigned, and instance fields written during render.
- Methods not used inside the class (`method-not-used-inside:x`), since a parent may call them through a ref. Classes a parent renders with a `ref` (`parent-holds-a-ref`).
- Decorators, subclasses of other components, classes used with `new`, `instanceof`, as a type or through `prototype`, nested and anonymous classes, getters, generators, private members and `super` calls other than `super(props)`.
- `defaultProps` that can't go in a parameter pattern: a dynamic or spread object, props read as a whole object, a rest pattern next to other reads, or any `defaultProps` in TypeScript (the types would need changing).
- A name that would collide in the new function (`name-collision:x`, `name-taken:useState`).
- `checkAfter` lists `componentDidMount-reads-a-DOM-ref` (`useEffect` runs after paint, `componentDidMount` before it, so a measurement may need `useLayoutEffect`) and `wrapped-by:<function>` for converted classes passed to a HOC such as `connect`, which may rely on a class instance (`withRef`, `forwardRef: true`).

## What it doesn't touch

- Lint fixes. Inner functions passed to JSX trip rules such as `react/jsx-no-bind`, and `react-hooks/exhaustive-deps` may ask for the functions a mount effect uses as dependencies. They are left as plain functions, without `useCallback`, because the class didn't memoize them either.
- Render batching. React 18 batches all `setState` calls, and the separate setters behave the same way. On React 17 and earlier, several setters called outside an event handler (in a timer or promise) render once each instead of once in total.
- `defaultProps` on function components are deprecated in React 18.3 and removed in 19, which is why they become parameter defaults. Other `defaultProps` in the project are left alone.
- Tests that reach into the instance (`wrapper.instance()`, `wrapper.state()` in Enzyme) or use `shallow` rendering on a component that is now a function.
- Classes that don't extend a React component class, and components already written as functions.

## Validation

Run on two React libraries pinned before their own hooks migrations, installed from their lockfiles, with their test suites and ESLint before and after. Neither has `eslint-plugin-react-hooks` configured or TypeScript sources.

| Project | Classes converted | Left for review | Tests before | Tests after | ESLint after |
| --- | --- | --- | --- | --- | --- |
| reactstrap 9.2.3 (`090bc1e`, React 16) | 8 of 24, in 8 files | 16 (4 `getDerivedStateFromProps`, 2 `defaultProps-shape`, 2 `defaultProps-with-whole-props`, 2 `method-not-used-inside:getRef`, 2 `state-read-after-setState`, 1 `parent-holds-a-ref`, 1 `field-written-in-render`, 1 `setState-updater-shape`, 1 `setState-callback`) | Jest: 89 suites, 856 passed | 856 passed | 7 new: 6 `react/jsx-no-bind`, 1 `react/prop-types` false positive on a renamed rest variable |
| react-tabs 3.2.3 (`517a056`, React 17) | 2 of 6, in 2 files | 4 (1 `getDerivedStateFromProps`, 1 `defaultProps-with-rest`, 1 `method-not-used-inside:getPanelsCount`, 1 nested class) | Jest: 67 passed, 1 skipped, 50 snapshots | 67 passed, 1 skipped, 50 snapshots | clean |

No files in either project were changed by hand. A second run on both converted projects changed no files.

## Existing tools

- `react-pure-component` (official, from react-codemod's `pure-component`) converts only stateless classes that have nothing but `render`.
- The community package `class-to-function-component` 0.1.7 (owner `kouroshko`, not an official package) also converts class components. It was not compared here, because the codemod registry could not be reached from the test machine.

This one converts state, effects, refs and context, and reports the classes it can't convert exactly instead of guessing.

## Development

```bash
pnpm install --ignore-workspace
pnpm test          # fixtures, plus a second run on each expected output
pnpm check-types
pnpm validate
npx codemod jssg test --callback -l tsx src/scripts/convert.ts tests/fixtures
```

`tests/fixtures` run the whole workflow. `tests/project-fixtures` cover the first step, which finds components that a parent renders with a `ref` anywhere in the project.

## License

MIT
