
# RunProgress


## Properties

Name | Type
------------ | -------------
`blocked` | number
`completed` | number
`failed` | number
`passed` | number
`percent` | number
`retest` | number
`skipped` | number
`total` | number
`untested` | number

## Example

```typescript
import type { RunProgress } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "blocked": null,
  "completed": null,
  "failed": null,
  "passed": null,
  "percent": null,
  "retest": null,
  "skipped": null,
  "total": null,
  "untested": null,
} satisfies RunProgress

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunProgress
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


