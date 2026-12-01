
# GenerateCodeResponse


## Properties

Name | Type
------------ | -------------
`code` | string
`context_files` | [Array&lt;ContextFileRef&gt;](ContextFileRef.md)
`framework` | string
`model` | string
`provider` | string

## Example

```typescript
import type { GenerateCodeResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "code": null,
  "context_files": null,
  "framework": null,
  "model": null,
  "provider": null,
} satisfies GenerateCodeResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as GenerateCodeResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


