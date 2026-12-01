
# ScopeChangeWarning


## Properties

Name | Type
------------ | -------------
`hidden_project_ids` | Array&lt;string&gt;
`values_retained` | boolean
`warning` | string

## Example

```typescript
import type { ScopeChangeWarning } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "hidden_project_ids": null,
  "values_retained": null,
  "warning": null,
} satisfies ScopeChangeWarning

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ScopeChangeWarning
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


