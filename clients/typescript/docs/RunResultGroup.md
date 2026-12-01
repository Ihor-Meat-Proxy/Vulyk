
# RunResultGroup


## Properties

Name | Type
------------ | -------------
`counts` | [StatusCounts](StatusCounts.md)
`key` | string
`label` | string
`pass_rate` | number

## Example

```typescript
import type { RunResultGroup } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "counts": null,
  "key": null,
  "label": null,
  "pass_rate": null,
} satisfies RunResultGroup

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunResultGroup
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


