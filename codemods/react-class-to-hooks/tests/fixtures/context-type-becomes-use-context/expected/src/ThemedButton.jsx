import React, { useContext } from 'react';
import { ThemeContext } from './theme';

export default function ThemedButton(props) {
  const context = useContext(ThemeContext);

  return <button style={{ background: context.background }} {...props} />;
}
